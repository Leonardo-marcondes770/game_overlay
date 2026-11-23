//! Core application state, lifecycle orchestration, and vector asset loading for GhostOverlay.

pub mod icons;
pub mod profile;
pub mod theme;
mod profile_management;
mod ui;

use egui::{Context, Pos2, TextureHandle};

use crate::resources::audio::GerenciadorAudio;
use crate::resources::crosshair::GerenciadorMira;
use crate::resources::filters::ModoDaltonismo;
use crate::resources::magnifying_glass::GerenciadorLupa;
use crate::resources::reader::reader::GerenciadorLeitor;
use crate::resources::view_comfort::GerenciadorConforto;
use crate::system::config::AppConfig;

pub use icons::{BancoIcones, Icone};
pub use profile::{CardFuncao, PerfilJogo};
pub use theme::aplicar_tema_ghost;

/// Active navigation section displayed in the main overlay window.
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum MenuTab {
    Profiles,
    Guide,
    Settings,
}

/// Rasterizes the vector SVG logo at high resolution (`512x512`) so it remains
/// sharp across high-DPI displays in both the floating launcher and the sidebar.
/// Note: `assets/logo_white.svg` must contain true vector paths (`<path>`) rather than
/// an embedded low-resolution bitmap (`<image>`).
fn load_logo_texture(ctx: &Context) -> Option<TextureHandle> {
    let svg_bytes = include_bytes!("../../assets/logo_white.svg");
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(svg_bytes, &options).ok()?;

    let target_dimension = 512.0_f32;
    let tree_size = tree.size();
    if tree_size.width() <= 0.0 || tree_size.height() <= 0.0 {
        return None;
    }

    let scale = (target_dimension / tree_size.width())
        .min(target_dimension / tree_size.height());
    let width = (tree_size.width() * scale).round().max(1.0) as u32;
    let height = (tree_size.height() * scale).round().max(1.0) as u32;

    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let color_image = egui::ColorImage::from_rgba_premultiplied(
        [width as usize, height as usize],
        pixmap.data(),
    );

    Some(ctx.load_texture(
        "ghost_overlay_logo",
        color_image,
        egui::TextureOptions::LINEAR,
    ))
}

/// Root state container holding active accessibility managers, saved game profiles,
/// and transient UI interaction flags.
pub struct GhostOverlayApp {
    pub config: AppConfig,
    pub lupa: GerenciadorLupa,
    pub leitor: GerenciadorLeitor,
    pub audio: GerenciadorAudio,
    pub mira: GerenciadorMira,
    pub conforto: GerenciadorConforto,
    pub icones: BancoIcones,
    pub logo_texture: Option<TextureHandle>,
    pub pos_logo_flutuante: Option<Pos2>,
    pub modo_menu_interativo: bool,
    pub aba_atual: MenuTab,
    pub perfil_atual: usize,
    pub perfis: Vec<PerfilJogo>,
    pub editando_nome_perfil: bool,
    pub editando_cards_perfil: bool,
    pub confirmando_exclusao_perfil: bool,
    pub deve_fechar: bool,
    pub card_arrastando: Option<CardFuncao>,
    pub card_destino_preview: Option<usize>,
    pub card_arrastando_altura: f32,
}

impl GhostOverlayApp {
    /// Initializes fonts, theme visuals, vector textures, saved configuration,
    /// and all background accessibility subsystems.
    pub fn new(ctx: &Context) -> Self {
        theme::configurar_fontes(ctx);
        aplicar_tema_ghost(ctx);

        let logo_texture = load_logo_texture(ctx);
        let icones = BancoIcones::carregar(ctx);
        let mut config = AppConfig::carregar();
        let default_config = AppConfig::default();

        let mut profiles = if config.perfis_salvos.is_empty() {
            vec![
                PerfilJogo::from_config("Perfil 1".to_string(), true, &config),
                PerfilJogo::from_config("Perfil 2".to_string(), false, &default_config),
                PerfilJogo::from_config("Perfil 3".to_string(), false, &default_config),
                PerfilJogo::from_config("Perfil 4".to_string(), false, &default_config),
            ]
        } else {
            config.perfis_salvos.clone()
        };

        let active_profile_idx = config
            .perfil_ativo_indice
            .min(profiles.len().saturating_sub(1));
        profiles[active_profile_idx].utilizado = true;

        let mut audio = GerenciadorAudio::new();
        let mut leitor = GerenciadorLeitor::new(ctx.clone());
        let mut lupa = GerenciadorLupa::new(ctx.clone());
        let mut mira = GerenciadorMira::default();
        let mut conforto = GerenciadorConforto::default();

        profiles[active_profile_idx].aplicar_ao_sistema(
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
            icones,
            logo_texture,
            pos_logo_flutuante: None,
            modo_menu_interativo: true,
            aba_atual: MenuTab::Profiles,
            perfil_atual: active_profile_idx,
            perfis: profiles,
            editando_nome_perfil: false,
            editando_cards_perfil: false,
            confirmando_exclusao_perfil: false,
            deve_fechar: false,
            card_arrastando: None,
            card_destino_preview: None,
            card_arrastando_altura: 150.0,
        }
    }

    /// Toggles visibility of the interactive configuration window and cancels
    /// any active screen-region selection modes when hiding.
    pub fn alternar_menu(&mut self) {
        self.modo_menu_interativo = !self.modo_menu_interativo;
        if !self.modo_menu_interativo {
            self.leitor.modo_selecao = false;
            self.lupa.selecionando_centro = false;
        }
    }

    /// Returns `true` when pointer events should be captured by the overlay
    /// instead of passing through to the underlying game window.
    pub fn deve_interceptar_mouse(&self, ctx: &Context) -> bool {
        if self.leitor.modo_selecao || self.lupa.selecionando_centro {
            return true;
        }
        if self.modo_menu_interativo || self.config.mostrar_logo_flutuante {
            return ctx.wants_pointer_input() || ctx.is_using_pointer();
        }
        false
    }

    /// Resets transient drag-and-drop card reordering state.
    pub(crate) fn limpar_estado_arraste(&mut self) {
        self.card_arrastando = None;
        self.card_destino_preview = None;
    }

    /// Advances background polling ticks for OCR screen reading and magnification.
    pub fn atualizar_tick(&mut self, ctx: &Context) {
        self.leitor.atualizar_tick(ctx);
        self.lupa.atualizar_tick(ctx);
    }

    /// Renders the active UI state (main window, region selector, or floating logo)
    /// along with all enabled real-time accessibility overlays.
    pub fn renderizar_ui(&mut self, ctx: &Context) {
        if self.modo_menu_interativo {
            self.render_main_window(ctx);
        } else if self.leitor.modo_selecao || self.lupa.selecionando_centro {
            self.leitor.executar_selecao_invisivel(ctx);
            self.lupa.executar_selecao_centro(ctx);

            if !self.leitor.modo_selecao && !self.lupa.selecionando_centro {
                self.modo_menu_interativo = true;
            }
        } else if self.config.mostrar_logo_flutuante {
            self.render_floating_logo(ctx);
        }

        self.conforto.renderizar_overlay(ctx);
        self.mira.renderizar_overlay(ctx);
        self.leitor.renderizar_overlay_debug(ctx);
        self.lupa.renderizar_janela(ctx);
    }

    /// Persists active profile settings to disk and resets system-wide color
    /// and audio effects before application shutdown.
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

        crate::resources::filters::atualizar_filtros(
            ModoDaltonismo::Desativado,
            0.0,
            1.0,
            1.0,
            1.0,
        );
        self.audio.set_ativo(false);
    }
}