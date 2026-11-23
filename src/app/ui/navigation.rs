//! Left navigation sidebar, profile management controls, and right content header
//! with inline top-banner profile renaming.

use egui::{
    Align, Color32, Context, Frame, Layout, Margin, Rect, RichText, Rounding, Sense,
    Stroke, Ui, Vec2,
};

use crate::app::theme::{
    COR_BRANCO, COR_CIANO, COR_DESTAQUE_AZUL, COR_FUNDO_JANELA, COR_FUNDO_SIDEBAR,
};
use crate::app::{GhostOverlayApp, Icone, MenuTab};

impl GhostOverlayApp {
    /// Renders the left navigation sidebar containing the vector brand logo,
    /// scrollable profile list, profile action controls, and bottom navigation tabs.
    pub(super) fn render_sidebar(&mut self, ui: &mut Ui, sidebar_rect: Rect) {
        ui.painter().rect_filled(
            sidebar_rect,
            Rounding {
                nw: 6.0,
                sw: 6.0,
                ne: 0.0,
                se: 0.0,
            },
            COR_FUNDO_SIDEBAR,
        );

        let sidebar_inner = sidebar_rect.shrink(14.0);
        let mut sidebar_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(sidebar_inner)
                .layout(Layout::top_down(Align::Min)),
        );

        // Brand header with high-resolution vector logo.
        sidebar_ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            if let Some(texture) = &self.logo_texture {
                ui.add(egui::Image::new(texture).max_size(Vec2::splat(80.0)));
            } else {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(80.0), Sense::hover());
                ui.painter()
                    .circle_stroke(rect.center(), 22.0, Stroke::new(2.0, COR_BRANCO));    
            }
            ui.add_space(4.0);
            ui.heading(RichText::new("Perfis de Jogos").color(COR_BRANCO).strong());
        });

        sidebar_ui.add_space(16.0);

        // Reserve space at the bottom for Profile Actions + Guide + Settings.
        let footer_height = 128.0;
        let list_max_height = (sidebar_ui.available_height() - footer_height).max(110.0);

        egui::ScrollArea::vertical()
            .id_salt("scroll_lista_perfis")
            .max_height(list_max_height)
            .show(&mut sidebar_ui, |ui| {
                let profile_count = self.perfis.len();
                for idx in 0..profile_count {
                    let is_selected =
                        self.aba_atual == MenuTab::Profiles && self.perfil_atual == idx;
                    let is_unused = !self.perfis[idx].utilizado;

                    let response = ui.add_sized(
                        [ui.available_width(), 32.0],
                        egui::Button::new(&self.perfis[idx].nome).selected(is_selected),
                    );

                    if !is_unused {
                    let bar_rect = Rect::from_min_size(
                        egui::pos2(response.rect.min.x + 2.0, response.rect.min.y + 5.0),
                        egui::vec2(3.0, response.rect.height() - 10.0),
                    );
                    ui.painter()
                        .rect_filled(bar_rect, Rounding::same(1.5), COR_CIANO);
                    }

                    if !is_selected && is_unused {
                        let dot_center =
                            egui::pos2(response.rect.min.x + 12.0, response.rect.center().y);
                        ui.painter().circle_filled(
                            dot_center,
                            6.5,
                            Color32::from_rgba_unmultiplied(0, 197, 175, 45),
                        );
                        ui.painter().circle_filled(dot_center, 4.0, COR_CIANO);
                    }

                    if response.clicked() {
                        self.aba_atual = MenuTab::Profiles;
                        self.trocar_perfil(idx);
                    }
                }

                ui.add_space(6.0);
                ui.scope(|ui| {
                    let widgets = &mut ui.visuals_mut().widgets;
                    widgets.inactive.bg_fill = COR_FUNDO_JANELA;
                    widgets.inactive.weak_bg_fill = COR_FUNDO_JANELA;
                    widgets.inactive.fg_stroke = Stroke::new(1.5, COR_BRANCO);
                    widgets.hovered.fg_stroke = Stroke::new(2.0, Color32::WHITE);
                    widgets.active.fg_stroke = Stroke::new(2.0, Color32::WHITE);

                    if ui
                        .add_sized(
                            [ui.available_width(), 32.0],
                            egui::Button::new("+ Novo Perfil"),
                        )
                        .clicked()
                    {
                        self.adicionar_novo_perfil();
                    }
                });
            });

        // Bottom-up footer stack: Settings -> Guide -> Profile Actions (directly above Guide).
        sidebar_ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(4.0);

            let settings_selected = self.aba_atual == MenuTab::Settings;
            let settings_button = if let Some(img) = self.icones.imagem(
                Icone::Config,
                15.0,
                if settings_selected {
                    Color32::WHITE
                } else {
                    COR_BRANCO
                },
            ) {
                egui::Button::image_and_text(img, "Configurações").selected(settings_selected)
            } else {
                egui::Button::new("Configurações").selected(settings_selected)
            };

            if ui
                .add_sized([sidebar_inner.width(), 32.0], settings_button)
                .clicked()
            {
                self.aba_atual = MenuTab::Settings;
                self.editando_nome_perfil = false;
                self.editando_cards_perfil = false;
                self.limpar_estado_arraste();
                self.confirmando_exclusao_perfil = false;
            }

            let guide_selected = self.aba_atual == MenuTab::Guide;
            let guide_button = if let Some(img) = self.icones.imagem(
                Icone::Guia,
                15.0,
                COR_BRANCO
            ) {
                egui::Button::image_and_text(img, "Guia").selected(guide_selected)
            } else {
                egui::Button::new("Guia").selected(guide_selected)
            };

            if ui
                .add_sized([sidebar_inner.width(), 32.0], guide_button)
                .clicked()
            {
                self.aba_atual = MenuTab::Guide;
                self.editando_nome_perfil = false;
                self.editando_cards_perfil = false;
                self.limpar_estado_arraste();
                self.confirmando_exclusao_perfil = false;
            }

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            self.render_sidebar_profile_actions(ui, sidebar_inner.width());
        });
    }

    /// Renders the Edit Cards, Rename Profile, and Delete Profile action buttons
    /// directly above the Guide tab inside the left sidebar panel.
    fn render_sidebar_profile_actions(&mut self, ui: &mut Ui, available_width: f32) {
        let spacing = 6.0;
        let button_width = ((available_width - spacing * 2.0) / 3.0).max(32.0);
        let button_size = Vec2::new(button_width, 30.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;

            // 1. Toggle Card Layout Editing
            let edit_tooltip = if self.editando_cards_perfil {
                "Concluir edição dos cards"
            } else {
                "Editar cards do perfil"
            };
            let mut edit_btn = if let Some(img) =
                self.icones.imagem(Icone::EditarCards, 15.0, Color32::WHITE)
            {
                egui::Button::image(img).min_size(button_size)
            } else {
                egui::Button::new("Editar").min_size(button_size)
            };
            if self.editando_cards_perfil {
                edit_btn = edit_btn.fill(COR_DESTAQUE_AZUL);
            }
            if ui.add(edit_btn).on_hover_text(edit_tooltip).clicked() {
                self.aba_atual = MenuTab::Profiles;
                self.editando_cards_perfil = !self.editando_cards_perfil;
                if !self.editando_cards_perfil {
                    self.limpar_estado_arraste();
                }
            }

            // 2. Rename Active Profile (opens editor in the top profile header)
            let mut rename_btn =
                if let Some(img) = self.icones.imagem(Icone::Renomear, 15.0, Color32::WHITE) {
                    egui::Button::image(img).min_size(button_size)
                } else {
                    egui::Button::new("Renomear").min_size(button_size)
                };
            if self.editando_nome_perfil {
                rename_btn = rename_btn.fill(COR_DESTAQUE_AZUL);
            }
            if ui
                .add(rename_btn)
                .on_hover_text("Renomear perfil atual")
                .clicked()
            {
                self.aba_atual = MenuTab::Profiles;
                self.editando_nome_perfil = !self.editando_nome_perfil;
            }

            // 3. Delete Active Profile (enabled only when more than one profile exists)
            let can_delete = self.perfis.len() > 1;
            let delete_tint = if can_delete {
                COR_BRANCO
            } else {
                Color32::from_gray(110)
            };
            let delete_btn =
                if let Some(img) = self.icones.imagem(Icone::Remover, 15.0, delete_tint) {
                    egui::Button::image(img).min_size(button_size)
                } else {
                    egui::Button::new("Excluir").min_size(button_size)
                };
            let delete_tooltip = if can_delete {
                "Excluir perfil atual"
            } else {
                "Você não pode excluir seu último perfil."
            };
            if ui
                .add_enabled(can_delete, delete_btn)
                .on_hover_text(delete_tooltip)
                .clicked()
            {
                self.confirmando_exclusao_perfil = true;
            }
        });
    }

    /// Renders the right content pane header and scrollable tab body.
    pub(super) fn render_content_area(&mut self, ui: &mut Ui, ctx: &Context, content_rect: Rect) {
        let content_inner = Rect::from_min_max(
            egui::pos2(content_rect.min.x + 18.0, content_rect.min.y + 14.0),
            egui::pos2(content_rect.max.x - 14.0, content_rect.max.y - 12.0),
        );
        let mut content_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content_inner)
                .layout(Layout::top_down(Align::Min)),
        );

        self.render_header(&mut content_ui);
        content_ui.add_space(12.0);

        egui::ScrollArea::vertical()
            .id_salt("scroll_conteudo_geral")
            .auto_shrink([false, false])
            .show(&mut content_ui, |ui| {
                Frame::none()
                    .inner_margin(Margin {
                        left: 0.0,
                        right: 18.0,
                        top: 0.0,
                        bottom: 12.0,
                    })
                    .show(ui, |ui| match self.aba_atual {
                        MenuTab::Profiles => self.renderizar_aba_perfis(ui, ctx),
                        MenuTab::Guide => self.renderizar_aba_guia(ui),
                        MenuTab::Settings => self.renderizar_aba_config(ui),
                    });
            });
    }

    /// Renders the top content header featuring the active tab/profile title
    /// and right-aligned window minimize/close actions.
    fn render_header(&mut self, ui: &mut Ui) {
        Frame::none()
            .inner_margin(Margin {
                left: 0.0,
                right: 14.0,
                top: 0.0,
                bottom: 0.0,
            })
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    match self.aba_atual {
                        MenuTab::Profiles => self.render_profile_title_banner(ui),
                        MenuTab::Guide => {
                            ui.label(
                                RichText::new("Guia de Uso")
                                    .size(21.0)
                                    .color(Color32::WHITE)
                                    .strong(),
                            );
                        }
                        MenuTab::Settings => {
                            ui.label(
                                RichText::new("Configurações")
                                    .size(21.0)
                                    .color(Color32::WHITE)
                                    .strong(),
                            );
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self
                            .icones
                            .botao_icone(
                                ui,
                                Icone::Fechar,
                                14.0,
                                COR_BRANCO,
                                "Fechar",
                                "Fechar Overlay",
                            )
                            .clicked()
                        {
                            self.deve_fechar = true;
                        }
                        if self
                            .icones
                            .botao_icone(
                                ui,
                                Icone::Minimizar,
                                14.0,
                                Color32::WHITE,
                                "Minimizar",
                                "Minimizar Menu (Shift+F11 para alternar)",
                            )
                            .clicked()
                        {
                            self.modo_menu_interativo = false;
                        }
                    });
                });
            });
    }

    /// Renders a thin vertical cyan accent rectangle alongside the active profile title,
    fn render_profile_title_banner(&mut self, ui: &mut Ui) {
        let profile_idx = self.perfil_atual;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;

            let (accent_rect, _) =
                ui.allocate_exact_size(Vec2::new(4.0, 34.0), Sense::hover());
            ui.painter()
                .rect_filled(accent_rect, Rounding::same(2.0), COR_CIANO);

            if self.editando_nome_perfil {
                if let Some(profile) = self.perfis.get_mut(profile_idx) {
                    let editor = ui.add(
                        egui::TextEdit::singleline(&mut profile.nome)
                            .desired_width(240.0)
                            .font(egui::FontId::proportional(18.0)),
                    );
                    editor.request_focus();

                    let save_clicked = self
                        .icones
                        .botao_icone(
                            ui,
                            Icone::Salvar,
                            14.0,
                            COR_BRANCO,
                            "Salvar",
                            "Salvar nome do perfil",
                        )
                        .clicked();

                    let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let escape_pressed = ui.input(|i| i.key_pressed(egui::Key::Escape));

                    if save_clicked || enter_pressed || escape_pressed {
                        if profile.nome.trim().is_empty() {
                            profile.nome = format!("Perfil {}", profile_idx + 1);
                        }
                        self.editando_nome_perfil = false;
                    }
                }
            } else {
                let profile_name = self
                    .perfis
                    .get(profile_idx)
                    .map(|p| p.nome.as_str())
                    .unwrap_or("Perfil");

                ui.label(
                    RichText::new(profile_name)
                        .size(28.0)
                        .color(Color32::WHITE)
                        .strong(),
                );
            }
        });
    }
}