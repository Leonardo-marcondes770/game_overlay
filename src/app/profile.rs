// src/app/profile.rs
use serde::{Deserialize, Serialize};
use crate::audio::GerenciadorAudio;
use crate::config::AppConfig;
use crate::crosshair::GerenciadorMira;
use crate::filtros::{self, ModoDaltonismo};
use crate::leitor::GerenciadorLeitor;
use crate::lupa::GerenciadorLupa;
use crate::viewComfort::GerenciadorConforto;

#[derive(Clone, Serialize, Deserialize)]
pub struct PerfilJogo {
    pub nome: String,
    pub utilizado: bool,
    pub filtro_atual: ModoDaltonismo,
    pub brilho: f32,
    pub contraste: f32,
    pub saturacao: f32,
    pub intensidade: f32,
    pub limitador_ligado: bool,
    pub limite_volume: f32,
    pub leitor_ativo: bool,
    pub tts_volume: f32,
    pub tts_velocidade: f32,
    pub tts_pitch: f32,
    pub leitura_periodica: bool,
    pub intervalo_leitura: f32,
    pub leitura_mouse: bool,
    pub largura_area_mouse: f32,
    pub altura_area_mouse: f32,
    pub lupa_ativa: bool,
    pub lupa_modo_mouse: bool,
    pub lupa_fator_zoom: f32,
    pub lupa_tamanho_janela: f32,
    pub lupa_pixel_art: bool,
    #[serde(default)]
    pub mira: GerenciadorMira,
    #[serde(default)]
    pub conforto: GerenciadorConforto,
}

impl PerfilJogo {
    pub fn from_config(nome: String, utilizado: bool, c: &AppConfig) -> Self {
        Self {
            nome,
            utilizado,
            filtro_atual: c.filtro_atual,
            brilho: c.brilho,
            contraste: c.contraste,
            saturacao: c.saturacao,
            intensidade: c.intensidade,
            limitador_ligado: c.limitador_ligado,
            limite_volume: c.limite_volume,
            leitor_ativo: c.leitor_ativo,
            tts_volume: c.tts_volume,
            tts_velocidade: c.tts_velocidade,
            tts_pitch: c.tts_pitch,
            leitura_periodica: c.leitura_periodica,
            intervalo_leitura: c.intervalo_leitura,
            leitura_mouse: c.leitura_mouse,
            largura_area_mouse: c.largura_area_mouse,
            altura_area_mouse: c.altura_area_mouse,
            lupa_ativa: c.lupa_ativa,
            lupa_modo_mouse: c.lupa_modo_mouse,
            lupa_fator_zoom: c.lupa_fator_zoom,
            lupa_tamanho_janela: c.lupa_tamanho_janela,
            lupa_pixel_art: c.lupa_pixel_art,
            mira: c.mira.clone(),
            conforto: c.conforto.clone(),
        }
    }

    pub fn atualizar_com_estado(
        &mut self,
        config: &AppConfig,
        leitor: &GerenciadorLeitor,
        lupa: &GerenciadorLupa,
        mira: &GerenciadorMira,
        conforto: &GerenciadorConforto,
    ) {
        self.utilizado = true;
        self.filtro_atual = config.filtro_atual;
        self.brilho = config.brilho;
        self.contraste = config.contraste;
        self.saturacao = config.saturacao;
        self.intensidade = config.intensidade;
        self.limitador_ligado = config.limitador_ligado;
        self.limite_volume = config.limite_volume;
        self.leitor_ativo = leitor.ativo;
        self.tts_volume = leitor.tts_volume;
        self.tts_velocidade = leitor.tts_velocidade;
        self.tts_pitch = leitor.tts_pitch;
        self.leitura_periodica = leitor.leitura_periodica;
        self.intervalo_leitura = leitor.intervalo_leitura;
        self.leitura_mouse = leitor.leitura_mouse;
        self.largura_area_mouse = leitor.largura_area_mouse;
        self.altura_area_mouse = leitor.altura_area_mouse;
        self.lupa_ativa = lupa.ativo;
        self.lupa_modo_mouse = lupa.modo_mouse;
        self.lupa_fator_zoom = lupa.fator_zoom;
        self.lupa_tamanho_janela = lupa.tamanho_janela;
        self.lupa_pixel_art = lupa.pixel_art;
        self.mira = mira.clone();
        self.conforto = conforto.clone();
    }

    pub fn aplicar_ao_sistema(
        &self,
        config: &mut AppConfig,
        audio: &mut GerenciadorAudio,
        leitor: &mut GerenciadorLeitor,
        lupa: &mut GerenciadorLupa,
        mira: &mut GerenciadorMira,
        conforto: &mut GerenciadorConforto,
    ) {
        config.filtro_atual = self.filtro_atual;
        config.brilho = self.brilho;
        config.contraste = self.contraste;
        config.saturacao = self.saturacao;
        config.intensidade = self.intensidade;
        config.limitador_ligado = self.limitador_ligado;
        config.limite_volume = self.limite_volume;

        audio.set_ativo(self.limitador_ligado);
        audio.set_limite(self.limite_volume);

        leitor.ativo = self.leitor_ativo;
        leitor.tts_volume = self.tts_volume;
        leitor.tts_velocidade = self.tts_velocidade;
        leitor.tts_pitch = self.tts_pitch;
        leitor.leitura_periodica = self.leitura_periodica;
        leitor.intervalo_leitura = self.intervalo_leitura;
        leitor.leitura_mouse = self.leitura_mouse;
        leitor.largura_area_mouse = self.largura_area_mouse;
        leitor.altura_area_mouse = self.altura_area_mouse;
        leitor.atualizar_config_tts();

        lupa.ativo = self.lupa_ativa;
        lupa.modo_mouse = self.lupa_modo_mouse;
        lupa.fator_zoom = self.lupa_fator_zoom;
        lupa.tamanho_janela = self.lupa_tamanho_janela;
        lupa.pixel_art = self.lupa_pixel_art;

        *mira = self.mira.clone();
        *conforto = self.conforto.clone();

        filtros::atualizar_filtros(
            self.filtro_atual,
            self.brilho,
            self.contraste,
            self.saturacao,
            self.intensidade,
        );
    }
}