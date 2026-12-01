//! Core application state, lifecycle orchestration, keyboard shortcuts, and vector asset
//! loading for GhostOverlay.

pub mod icons;
pub mod profile;
pub mod theme;
mod profile_management;
mod ui;

use egui::{Context, Key, Pos2, TextureHandle};

use crate::resources::crosshair::GerenciadorMira;
use crate::resources::filters::ModoDaltonismo;
use crate::resources::magnifying_glass::GerenciadorLupa;
use crate::resources::reader::reader::GerenciadorLeitor;
use crate::resources::view_comfort::GerenciadorConforto;
use crate::system::config::AppConfig;
use crate::system::hotkeys::{
    capturar_combinacao_egui, AcaoAtalho, ResultadoCapturaAtalho, TOTAL_ACOES_ATALHO,
};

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

/// Rasterizes an embedded SVG into an `egui::TextureHandle` at `target_dimension`
/// (`2x` supersampled) with linear filtering, returning `None` if the SVG renders empty.
fn load_svg_texture(
    ctx: &Context,
    name: &str,
    svg_bytes: &[u8],
    target_dimension: f32,
) -> Option<TextureHandle> {
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(svg_bytes, &options).ok()?;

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

    if !pixmap.data().chunks_exact(4).any(|px| px[3] > 0) {
        return None;
    }

    let color_image = egui::ColorImage::from_rgba_premultiplied(
        [width as usize, height as usize],
        pixmap.data(),
    );

    Some(ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR))
}

/// Root state container holding active accessibility managers, saved game profiles,
/// and transient UI interaction flags.
pub struct GhostOverlayApp {
    pub config: AppConfig,
    pub lupa: GerenciadorLupa,
    pub leitor: GerenciadorLeitor,
    pub mira: GerenciadorMira,
    pub conforto: GerenciadorConforto,
    pub icones: BancoIcones,
    pub logo_texture: Option<TextureHandle>,
    pub floating_logo_texture: Option<TextureHandle>,
    pub pos_logo_flutuante: Option<Pos2>,
    pub modo_menu_interativo: bool,
    pub aba_atual: MenuTab,
    pub perfil_atual: usize,
    pub perfis: Vec<PerfilJogo>,
    pub editando_nome_perfil: bool,
    pub editando_cards_perfil: bool,
    pub confirmando_exclusao_perfil: bool,
    pub confirmando_restaurar_padroes: bool,
    pub deve_fechar: bool,
    pub card_arrastando: Option<CardFuncao>,
    pub card_destino_preview: Option<usize>,
    pub card_arrastando_altura: f32,
    pub capturando_atalho: Option<AcaoAtalho>,
    pub erros_registro_atalhos: [Option<String>; TOTAL_ACOES_ATALHO],
    pub janela_maximizada: bool,
    pub restaurar_geometria_pendente: bool,
    pub rect_janela_restaurada: Option<egui::Rect>,
}

impl GhostOverlayApp {
    /// Initializes fonts, theme visuals, vector textures, saved configuration,
    /// and all background accessibility subsystems.
    pub fn new(ctx: &Context) -> Self {
        theme::configurar_fontes(ctx);
        aplicar_tema_ghost(ctx);

        let logo_texture = load_svg_texture(
            ctx,
            "ghost_overlay_logo",
            include_bytes!("../../assets/logo_white.svg"),
            160.0,
        );
        let floating_logo_texture = load_svg_texture(
            ctx,
            "ghost_overlay_floating_logo",
            include_bytes!("../../assets/OverlayContrast.svg"),
            96.0,
        );
        let icones = BancoIcones::carregar(ctx);
        let mut config = AppConfig::carregar();
        config.mostrar_logo_flutuante = true;

        let mut profiles = if config.perfis_salvos.is_empty() {
            vec![
                PerfilJogo::novo_padrao("Perfil 1".to_string(), true),
                PerfilJogo::novo_padrao("Perfil 2".to_string(), false),
                PerfilJogo::novo_padrao("Perfil 3".to_string(), false),
                PerfilJogo::novo_padrao("Perfil 4".to_string(), false),
            ]
        } else {
            config.perfis_salvos.clone()
        };

        let active_profile_idx = config
            .perfil_ativo_indice
            .min(profiles.len().saturating_sub(1));
        profiles[active_profile_idx].utilizado = true;

        config.perfis_salvos = profiles.clone();
        config.perfil_ativo_indice = active_profile_idx;

        let mut leitor = GerenciadorLeitor::new(ctx.clone());
        let mut lupa = GerenciadorLupa::new(ctx.clone());
        let mut mira = GerenciadorMira::default();
        let mut conforto = GerenciadorConforto::default();

        profiles[active_profile_idx].aplicar_ao_sistema(
            config.overlay_ativo,
            &mut leitor,
            &mut lupa,
            &mut mira,
            &mut conforto,
        );

        Self {
            config,
            lupa,
            leitor,
            mira,
            conforto,
            icones,
            logo_texture,
            floating_logo_texture,
            pos_logo_flutuante: None,
            modo_menu_interativo: true,
            aba_atual: MenuTab::Profiles,
            perfil_atual: active_profile_idx,
            perfis: profiles,
            editando_nome_perfil: false,
            editando_cards_perfil: false,
            confirmando_exclusao_perfil: false,
            confirmando_restaurar_padroes: false,
            deve_fechar: false,
            card_arrastando: None,
            card_destino_preview: None,
            card_arrastando_altura: 150.0,
            capturando_atalho: None,
            erros_registro_atalhos: std::array::from_fn(|_| None),
            janela_maximizada: false,
            restaurar_geometria_pendente: false,
            rect_janela_restaurada: None,
        }
    }

    /// Toggles visibility of the interactive configuration window and cancels
    /// any active screen-region selection or keybind capture modes when hiding.
    pub fn alternar_menu(&mut self) {
        self.modo_menu_interativo = !self.modo_menu_interativo;
        if !self.modo_menu_interativo {
            self.leitor.modo_selecao = false;
            self.lupa.selecionando_centro = false;
            self.capturando_atalho = None;
        } else if self.config.leitor_overlay_ativo {
            self.leitor
                .falar_interface("Menu do GhostOverlay aberto. Use Tab para navegar.");
        }
    }

    /// Toggles the master overlay switch globally and announces the new state
    /// when the built-in UI screen reader is enabled.
    pub fn alternar_overlay_global(&mut self) {
        self.toggle_all_modules();
        if self.config.leitor_overlay_ativo {
            let msg = if self.config.overlay_ativo {
                "Overlay ativado."
            } else {
                "Overlay desativado."
            };
            self.leitor.falar_interface(msg);
        }
    }

    /// Toggles the built-in overlay UI screen reader globally.
    pub fn alternar_leitor_interface(&mut self) {
        self.config.leitor_overlay_ativo = !self.config.leitor_overlay_ativo;
        self.config.marcar_sujo();
        if self.config.leitor_overlay_ativo {
            self.leitor
                .falar_interface("Leitor da interface do overlay ativado. Use Tab para navegar.");
        } else {
            self.leitor.parar_leitura();
        }
    }

    /// Toggles an individual accessibility module globally from its customizable hotkey.
    pub fn alternar_modulo(&mut self, card: CardFuncao) {
        let idx = self.perfil_atual;

        let modulo_ativo = match card {
            CardFuncao::AjustesImagem => self.perfis[idx].imagem.imagem_ativa,
            CardFuncao::FiltroDaltonismo => self.perfis[idx].daltonismo.filtro_ativo,
            CardFuncao::MiraAuxiliar => self.mira.ativo,
            CardFuncao::Lupa => self.lupa.ativo,
            CardFuncao::LeitorFixo => self.leitor.ativo_fixo,
            CardFuncao::LeitorMouse => self.leitor.ativo_mouse,
            CardFuncao::ConfortoVisual => self.conforto.ativo,
        };

        let novo_estado = !(self.config.overlay_ativo && modulo_ativo);

        if novo_estado && !self.config.overlay_ativo {
            self.config.overlay_ativo = true;
            self.perfis[idx].aplicar_ao_sistema(
                true,
                &mut self.leitor,
                &mut self.lupa,
                &mut self.mira,
                &mut self.conforto,
            );
        }

        if novo_estado && !self.perfis[idx].cards_ativos.contains(&card) {
            self.perfis[idx].cards_ativos.push(card);
        }

        match card {
            CardFuncao::AjustesImagem => {
                self.perfis[idx].imagem.imagem_ativa = novo_estado;
                self.perfis[idx].aplicar_filtros_visuais(self.config.overlay_ativo);
            }
            CardFuncao::FiltroDaltonismo => {
                self.perfis[idx].daltonismo.filtro_ativo = novo_estado;
                self.perfis[idx].aplicar_filtros_visuais(self.config.overlay_ativo);
            }
            CardFuncao::MiraAuxiliar => {
                self.mira.ativo = novo_estado;
                self.perfis[idx].mira.ativo = novo_estado;
            }
            CardFuncao::Lupa => {
                self.lupa.ativo = novo_estado;
                self.perfis[idx].lupa.lupa_ativa = novo_estado;
                if !novo_estado {
                    self.lupa.selecionando_centro = false;
                }
            }
            CardFuncao::LeitorFixo => {
                self.leitor.ativo_fixo = novo_estado;
                self.perfis[idx].leitor.leitor_fixo_ativo = novo_estado;
                if !novo_estado {
                    self.leitor.modo_selecao = false;
                    if !self.leitor.ativo_mouse {
                        self.leitor.parar_leitura();
                    }
                }
            }
            CardFuncao::LeitorMouse => {
                self.leitor.ativo_mouse = novo_estado;
                self.perfis[idx].leitor.leitor_mouse_ativo = novo_estado;
                if !novo_estado && !self.leitor.ativo_fixo {
                    self.leitor.parar_leitura();
                }
            }
            CardFuncao::ConfortoVisual => {
                self.conforto.ativo = novo_estado;
                self.perfis[idx].conforto.ativo = novo_estado;
            }
        }

        self.config.marcar_sujo();

        if self.config.leitor_overlay_ativo {
            let estado_str = if novo_estado { "ativado" } else { "desativado" };
            self.leitor
                .falar_interface(&format!("{} {}.", card.titulo(), estado_str));
        }
    }

    /// Cycles to the previous saved profile globally (up).
    pub fn voltar_perfil_anterior(&mut self) {
        if self.perfis.len() <= 1 {
            return;
        }
        let anterior = if self.perfil_atual == 0 {
            self.perfis.len() - 1
        } else {
            self.perfil_atual - 1
        };
        self.trocar_perfil(anterior);
        if self.config.leitor_overlay_ativo {
            let nome = self.perfis[anterior].nome.clone();
            self.leitor
                .falar_interface(&format!("Perfil {} selecionado.", nome));
        }
    }

    /// Cycles to the next saved profile globally (down).
    pub fn avancar_proximo_perfil(&mut self) {
        if self.perfis.len() <= 1 {
            return;
        }
        let proximo = (self.perfil_atual + 1) % self.perfis.len();
        self.trocar_perfil(proximo);
        if self.config.leitor_overlay_ativo {
            let nome = self.perfis[proximo].nome.clone();
            self.leitor
                .falar_interface(&format!("Perfil {} selecionado.", nome));
        }
    }

    /// Returns `true` when pointer events should be captured by the overlay
    /// instead of passing through to the underlying game window.
    pub fn deve_interceptar_mouse(&self, ctx: &Context) -> bool {
        if self.config.overlay_ativo && (self.leitor.modo_selecao || self.lupa.selecionando_centro) {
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

    /// Imports a validated profile, deduplicates its name if needed, activates it,
    /// and persists the updated profile list to disk. Returns the final profile name.
    pub(crate) fn importar_perfil(&mut self, mut perfil: PerfilJogo) -> String {
        self.salvar_estado_no_perfil_atual();

        let base_nome = perfil.nome.trim().to_string();
        let mut nome_final = base_nome.clone();
        let mut contador = 2usize;

        while self
            .perfis
            .iter()
            .any(|p| p.nome.eq_ignore_ascii_case(&nome_final))
        {
            if contador == 2 {
                nome_final = format!("{} (Importado)", base_nome);
            } else {
                nome_final = format!("{} (Importado {})", base_nome, contador);
            }
            contador += 1;
        }

        perfil.nome = nome_final.clone();
        perfil.utilizado = true;

        self.perfis.push(perfil);
        let novo_idx = self.perfis.len() - 1;
        self.trocar_perfil(novo_idx);
        self.config.salvar();

        nome_final
    }

    /// Advances debounced auto-save and background polling ticks for OCR screen reading
    /// and magnification while the master overlay switch is active.
    pub fn atualizar_tick(&mut self, ctx: &Context) {
        self.processar_auto_save(ctx);

        if self.config.overlay_ativo {
            self.leitor.atualizar_tick(ctx);
            self.lupa.atualizar_tick(ctx);
        }
    }

    fn processar_auto_save(&mut self, ctx: &Context) {
        if !self.config.dirty {
            return;
        }
        let debounce = std::time::Duration::from_secs(1);
        if let Some(since) = self.config.last_dirty_at {
            let elapsed = since.elapsed();
            if elapsed >= debounce {
                self.salvar_estado_no_perfil_atual();
                self.config.salvar();
            } else {
                ctx.request_repaint_after(debounce - elapsed);
            }
        }
    }

    /// Processes keybind recording and internal keyboard shortcuts for overlay
    /// navigation, tab switching, and profile selection.
    fn processar_atalhos_teclado(&mut self, ctx: &Context) {
        if let Some(acao_alvo) = self.capturando_atalho {
            if let Some(resultado) = capturar_combinacao_egui(ctx) {
                match resultado {
                    ResultadoCapturaAtalho::Cancelado => {
                        self.capturando_atalho = None;
                        if self.config.leitor_overlay_ativo {
                            self.leitor
                                .falar_interface("Alteração de atalho cancelada.");
                        }
                    }
                    ResultadoCapturaAtalho::Capturado(novo_atalho) => {
                        *self.config.atalhos.obter_mut(acao_alvo) = novo_atalho;
                        self.config.marcar_sujo();
                        self.capturando_atalho = None;
                        if self.config.leitor_overlay_ativo {
                            self.leitor.falar_interface(&format!(
                                "Atalho {} definido para {}.",
                                acao_alvo.titulo(),
                                novo_atalho.descricao_falada()
                            ));
                        }
                    }
                }
            }
            return;
        }

        if !self.modo_menu_interativo {
            return;
        }

        let ctrl = ctx.input(|i| i.modifiers.ctrl);
        let wants_text = ctx.wants_keyboard_input();

        // Ctrl + ArrowUp / ArrowDown cycles profiles inside the menu.
        if ctrl && !wants_text && ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
            self.aba_atual = MenuTab::Profiles;
            self.voltar_perfil_anterior();
            return;
        }
        if ctrl && !wants_text && ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
            self.aba_atual = MenuTab::Profiles;
            self.avancar_proximo_perfil();
            return;
        }

        // Ctrl + P / G / K switch main tabs.
        if ctrl && ctx.input(|i| i.key_pressed(Key::P)) {
            self.aba_atual = MenuTab::Profiles;
            self.editando_nome_perfil = false;
            self.editando_cards_perfil = false;
            self.limpar_estado_arraste();
            if self.config.leitor_overlay_ativo {
                self.leitor.falar_interface("Aba Perfis");
            }
            return;
        }
        if ctrl && ctx.input(|i| i.key_pressed(Key::G)) {
            self.aba_atual = MenuTab::Guide;
            self.editando_nome_perfil = false;
            self.editando_cards_perfil = false;
            self.limpar_estado_arraste();
            if self.config.leitor_overlay_ativo {
                self.leitor.falar_interface("Aba Guia");
            }
            return;
        }
        if ctrl && ctx.input(|i| i.key_pressed(Key::K)) {
            self.aba_atual = MenuTab::Settings;
            self.editando_nome_perfil = false;
            self.editando_cards_perfil = false;
            self.limpar_estado_arraste();
            if self.config.leitor_overlay_ativo {
                self.leitor.falar_interface("Aba Configurações");
            }
            return;
        }

        // Ctrl + 1..=9 switches directly to profiles 1..9.
        if ctrl {
            let num_keys = [
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
                Key::Num9,
            ];
            for (idx, key) in num_keys.iter().enumerate() {
                if ctx.input(|i| i.key_pressed(*key)) && idx < self.perfis.len() {
                    self.aba_atual = MenuTab::Profiles;
                    self.trocar_perfil(idx);
                    if self.config.leitor_overlay_ativo {
                        let nome = self.perfis[idx].nome.clone();
                        self.leitor
                            .falar_interface(&format!("Perfil {} selecionado", nome));
                    }
                    return;
                }
            }
        }

        // Escape exits active modals, card edit mode, or minimizes the menu.
        if !wants_text && ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.confirmando_exclusao_perfil {
                self.confirmando_exclusao_perfil = false;
            } else if self.confirmando_restaurar_padroes {
                self.confirmando_restaurar_padroes = false;
            } else if self.editando_cards_perfil {
                self.editando_cards_perfil = false;
                self.limpar_estado_arraste();
                if self.config.leitor_overlay_ativo {
                    self.leitor
                        .falar_interface("Organização dos módulos concluída");
                }
            } else {
                self.modo_menu_interativo = false;
                if self.config.leitor_overlay_ativo {
                    self.leitor.falar_interface("Menu minimizado");
                }
            }
        }
    }

    /// Renders the active UI state (main window, region selector, or floating logo)
    /// along with all enabled real-time accessibility overlays when `overlay_ativo` is true.
    pub fn renderizar_ui(&mut self, ctx: &Context) {
        self.processar_atalhos_teclado(ctx);

        theme::definir_estado_master_ui(ctx, self.config.overlay_ativo);
        theme::definir_estado_leitor_ui(ctx, self.config.leitor_overlay_ativo);

        if self.modo_menu_interativo {
            self.render_main_window(ctx);
        } else if self.config.overlay_ativo
            && (self.leitor.modo_selecao || self.lupa.selecionando_centro)
        {
            self.leitor.executar_selecao_invisivel(ctx);
            self.lupa.executar_selecao_centro(ctx);

            if !self.leitor.modo_selecao && !self.lupa.selecionando_centro {
                self.modo_menu_interativo = true;
            }
        } else if self.config.mostrar_logo_flutuante {
            self.render_floating_logo(ctx);
        }

        if self.config.overlay_ativo {
            self.conforto.renderizar_overlay(ctx);
            self.mira.renderizar_overlay(ctx);
            self.leitor.renderizar_visualizador(ctx);
            self.lupa.renderizar_janela(ctx);
        }

        if self.config.leitor_overlay_ativo {
            if let Some(texto_ui) = theme::consumir_fala_ui(ctx) {
                self.leitor.falar_interface(&texto_ui);
            }
        }
    }

    /// Persists active profile settings to disk and resets system-wide color
    /// effects before application shutdown.
    pub fn salvar_e_fechar(&mut self) {
        self.salvar_estado_no_perfil_atual();
        self.config.salvar();

        crate::resources::filters::atualizar_filtros(
            ModoDaltonismo::Desativado,
            0.0,
            1.0,
            1.0,
            1.0,
        );
    }
}