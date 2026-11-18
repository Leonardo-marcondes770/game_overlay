// src/app/mod.rs
pub mod profile;
pub mod tema;
mod ui;

use egui::{Context, Pos2, TextureHandle};
use crate::audio::GerenciadorAudio;
use crate::config::AppConfig;
use crate::crosshair::GerenciadorMira;
use crate::filtros::{self, ModoDaltonismo};
use crate::leitor::GerenciadorLeitor;
use crate::lupa::GerenciadorLupa;
use crate::viewComfort::GerenciadorConforto;

pub use profile::PerfilJogo;
pub use tema::aplicar_tema_ghost;

#[derive(PartialEq, Clone, Copy)]
pub enum AbaMenu {
    Perfis,
    Guia,
    Config,
}

fn carregar_textura_logo(ctx: &Context) -> Option<TextureHandle> {
    let bytes = include_bytes!("../../assets/logo.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("ghost_overlay_logo", color_image, egui::TextureOptions::LINEAR))
}

pub struct GhostOverlayApp {
    pub config: AppConfig,
    pub lupa: GerenciadorLupa,
    pub leitor: GerenciadorLeitor,
    pub audio: GerenciadorAudio,
    pub mira: GerenciadorMira,
    pub conforto: GerenciadorConforto,
    pub logo_texture: Option<TextureHandle>,
    pub pos_logo_flutuante: Option<Pos2>,
    pub modo_menu_interativo: bool,
    pub aba_atual: AbaMenu,
    pub perfil_atual: usize,
    pub perfis: Vec<PerfilJogo>,
    pub editando_nome_perfil: bool,
    pub confirmando_exclusao_perfil: bool,
    pub deve_fechar: bool,
}

impl GhostOverlayApp {
    pub fn new(ctx: &Context) -> Self {
        tema::configurar_fontes(ctx);
        aplicar_tema_ghost(ctx);

        let logo_texture = carregar_textura_logo(ctx);
        let mut config = AppConfig::carregar();
        let padrao = AppConfig::default();

        let mut perfis = if config.perfis_salvos.is_empty() {
            vec![
                PerfilJogo::from_config("Perfil 1".to_string(), true, &config),
                PerfilJogo::from_config("Perfil 2".to_string(), false, &padrao),
                PerfilJogo::from_config("Perfil 3".to_string(), false, &padrao),
                PerfilJogo::from_config("Perfil 4".to_string(), false, &padrao),
            ]
        } else {
            config.perfis_salvos.clone()
        };

        let perfil_atual = config
            .perfil_ativo_indice
            .min(perfis.len().saturating_sub(1));
        perfis[perfil_atual].utilizado = true;

        let mut audio = GerenciadorAudio::new();
        let mut leitor = GerenciadorLeitor::new(ctx.clone());
        let mut lupa = GerenciadorLupa::new(ctx.clone());
        let mut mira = GerenciadorMira::default();
        let mut conforto = GerenciadorConforto::default();

        perfis[perfil_atual].aplicar_ao_sistema(
            &mut config,
            &mut audio,
            &mut leitor,
            &mut lupa,
            &mut mira,
            &mut conforto,
        );

        Self {
            config,
            lupa,
            leitor,
            audio,
            mira,
            conforto,
            logo_texture,
            pos_logo_flutuante: None,
            modo_menu_interativo: true,
            aba_atual: AbaMenu::Perfis,
            perfil_atual,
            perfis,
            editando_nome_perfil: false,
            confirmando_exclusao_perfil: false,
            deve_fechar: false,
        }
    }

    pub fn alternar_menu(&mut self) {
        self.modo_menu_interativo = !self.modo_menu_interativo;
        if !self.modo_menu_interativo {
            self.leitor.modo_selecao = false;
            self.lupa.selecionando_centro = false;
        }
    }

    pub fn deve_interceptar_mouse(&self, ctx: &Context) -> bool {
        if self.leitor.modo_selecao || self.lupa.selecionando_centro {
            return true;
        }
        if self.modo_menu_interativo || self.config.mostrar_logo_flutuante {
            return ctx.wants_pointer_input() || ctx.is_using_pointer();
        }
        false
    }

    pub(crate) fn salvar_estado_no_perfil_atual(&mut self) {
        if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
            perfil.atualizar_com_estado(
                &self.config,
                &self.leitor,
                &self.lupa,
                &self.mira,
                &self.conforto,
            );
        }
    }

    pub(crate) fn trocar_perfil(&mut self, novo_indice: usize) {
        if novo_indice == self.perfil_atual || novo_indice >= self.perfis.len() {
            return;
        }
        self.salvar_estado_no_perfil_atual();
        self.editando_nome_perfil = false;
        self.confirmando_exclusao_perfil = false;
        self.aplicar_perfil_indice(novo_indice);
    }

    fn aplicar_perfil_indice(&mut self, indice: usize) {
        self.perfil_atual = indice;
        self.perfis[indice].utilizado = true;

        let perfil = self.perfis[indice].clone();
        perfil.aplicar_ao_sistema(
            &mut self.config,
            &mut self.audio,
            &mut self.leitor,
            &mut self.lupa,
            &mut self.mira,
            &mut self.conforto,
        );
    }

    pub(crate) fn adicionar_novo_perfil(&mut self) {
        let numero = self.perfis.len() + 1;
        let padrao = AppConfig::default();
        self.perfis.push(PerfilJogo::from_config(
            format!("Perfil {}", numero),
            false,
            &padrao,
        ));
    }

    pub(crate) fn excluir_perfil_atual(&mut self) {
        if self.perfis.len() <= 1 {
            return;
        }
        self.perfis.remove(self.perfil_atual);
        self.editando_nome_perfil = false;
        self.confirmando_exclusao_perfil = false;
        let novo_indice = self.perfil_atual.min(self.perfis.len() - 1);
        self.aplicar_perfil_indice(novo_indice);
    }

    pub fn atualizar_tick(&mut self, ctx: &Context) {
        self.leitor.atualizar_tick(ctx);
        self.lupa.atualizar_tick(ctx);
    }

    pub fn renderizar_ui(&mut self, ctx: &Context) {
        if self.modo_menu_interativo {
            self.renderizar_janela_principal(ctx);
        } else if self.leitor.modo_selecao || self.lupa.selecionando_centro {
            self.leitor.executar_selecao_invisivel(ctx);
            self.lupa.executar_selecao_centro(ctx);

            if !self.leitor.modo_selecao && !self.lupa.selecionando_centro {
                self.modo_menu_interativo = true;
            }
        } else if self.config.mostrar_logo_flutuante {
            self.renderizar_logo_flutuante(ctx);
        }

        self.conforto.renderizar_overlay(ctx);
        self.mira.renderizar_overlay(ctx);
        self.leitor.renderizar_overlay_debug(ctx);
        self.lupa.renderizar_janela(ctx);
    }

    pub fn salvar_e_fechar(&mut self) {
        self.salvar_estado_no_perfil_atual();
        self.config.perfis_salvos = self.perfis.clone();
        self.config.perfil_ativo_indice = self.perfil_atual;

        self.config.leitor_ativo = self.leitor.ativo;
        self.config.tts_volume = self.leitor.tts_volume;
        self.config.tts_velocidade = self.leitor.tts_velocidade;
        self.config.tts_pitch = self.leitor.tts_pitch;
        self.config.leitura_periodica = self.leitor.leitura_periodica;
        self.config.intervalo_leitura = self.leitor.intervalo_leitura;
        self.config.leitura_mouse = self.leitor.leitura_mouse;
        self.config.largura_area_mouse = self.leitor.largura_area_mouse;
        self.config.altura_area_mouse = self.leitor.altura_area_mouse;

        self.config.lupa_ativa = self.lupa.ativo;
        self.config.lupa_modo_mouse = self.lupa.modo_mouse;
        self.config.lupa_fator_zoom = self.lupa.fator_zoom;
        self.config.lupa_tamanho_janela = self.lupa.tamanho_janela;
        self.config.lupa_pixel_art = self.lupa.pixel_art;

        self.config.mira = self.mira.clone();
        self.config.conforto = self.conforto.clone();

        self.config.salvar();

        filtros::atualizar_filtros(ModoDaltonismo::Desativado, 0.0, 1.0, 1.0, 1.0);
        self.audio.set_ativo(false);
    }
}