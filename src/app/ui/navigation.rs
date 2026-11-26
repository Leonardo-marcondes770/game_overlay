//! Left navigation sidebar, profile management controls, and right content header
//! featuring immediate focus visibility on open, scroll tracking, and UI screen-reader support.

use egui::{
    Align, Color32, Context, Frame, Id, Key, Layout, Margin, Rect, RichText, Rounding, Sense,
    Stroke, Ui, Vec2,
};

use crate::app::theme::{
    limpar_ultimo_interagido, registrar_leitura_ui, toggle_switch_master, COR_BRANCO, COR_CIANO,
    COR_DESTAQUE_AZUL, COR_FUNDO_JANELA, COR_FUNDO_SIDEBAR,
};
use crate::app::{GhostOverlayApp, Icone, MenuTab};

const ID_ULTIMO_PASSO_MENU: &str = "ghost_overlay_ultimo_passo_menu";

impl GhostOverlayApp {
    /// Renders the left navigation sidebar with balanced logo and button padding.
    pub(super) fn render_sidebar(&mut self, ui: &mut Ui, sidebar_rect: Rect) {
        let current_pass = ui.ctx().cumulative_pass_nr();
        let last_menu_pass = ui
            .ctx()
            .data(|d| d.get_temp::<u64>(Id::new(ID_ULTIMO_PASSO_MENU)).unwrap_or(0));
        let menu_just_opened = current_pass > last_menu_pass.saturating_add(1);
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new(ID_ULTIMO_PASSO_MENU), current_pass));

        if menu_just_opened {
            limpar_ultimo_interagido(ui.ctx());
        }

        ui.painter().rect_filled(
            sidebar_rect,
            Rounding {
                nw: 8.0,
                sw: 8.0,
                ne: 0.0,
                se: 0.0,
            },
            COR_FUNDO_SIDEBAR,
        );

        let sidebar_inner = Rect::from_min_max(
            egui::pos2(sidebar_rect.min.x + 10.0, sidebar_rect.min.y + 16.0),
            egui::pos2(sidebar_rect.max.x - 10.0, sidebar_rect.max.y - 10.0),
        );
        let mut sidebar_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(sidebar_inner)
                .layout(Layout::top_down(Align::Min)),
        );
        sidebar_ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);

        // Brand header with dedicated padding around the logo.
        sidebar_ui.vertical_centered(|ui| {
            ui.add_space(6.0);
            if let Some(texture) = &self.logo_texture {
                ui.add(egui::Image::new(texture).max_size(Vec2::splat(76.0)));
            } else {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(76.0), Sense::hover());
                ui.painter()
                    .circle_stroke(rect.center(), 22.0, Stroke::new(2.0, COR_BRANCO));
            }
            ui.add_space(10.0);
            ui.heading(RichText::new("Perfis de Jogos").color(COR_BRANCO).strong());
        });

        sidebar_ui.add_space(14.0);

        // Reserve space at the bottom for Profile Actions + Separator + Guide + Settings.
        let footer_height = 142.0;
        let list_max_height = (sidebar_ui.available_height() - footer_height).max(96.0);
        let no_widget_focused = ui.ctx().memory(|m| m.focused()).is_none();
        let arrow_pressed = ui.ctx().input(|i| {
            i.key_pressed(Key::ArrowDown)
                || i.key_pressed(Key::ArrowUp)
                || i.key_pressed(Key::ArrowLeft)
                || i.key_pressed(Key::ArrowRight)
        });
        let should_claim_initial_focus = menu_just_opened || (no_widget_focused && arrow_pressed);

        egui::ScrollArea::vertical()
            .id_salt("scroll_lista_perfis")
            .max_height(list_max_height)
            .show(&mut sidebar_ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                let full_width = ui.available_width();
                let profile_count = self.perfis.len();

                for idx in 0..profile_count {
                    let is_selected =
                        self.aba_atual == MenuTab::Profiles && self.perfil_atual == idx;
                    let is_unused = !self.perfis[idx].utilizado;

                    let response = ui.add_sized(
                        [full_width, 34.0],
                        egui::Button::new(&self.perfis[idx].nome)
                            .rounding(Rounding::same(5.0))
                            .selected(is_selected),
                    );

                    if is_selected && should_claim_initial_focus {
                        response.request_focus();
                        response.scroll_to_me(Some(Align::Center));
                        ui.ctx().request_repaint();
                    }

                    if !is_unused {
                        let bar_rect = Rect::from_min_size(
                            egui::pos2(response.rect.min.x + 4.0, response.rect.min.y + 6.0),
                            egui::vec2(3.0, response.rect.height() - 12.0),
                        );
                        ui.painter()
                            .rect_filled(bar_rect, Rounding::same(1.5), COR_CIANO);
                    }

                    if !is_selected && is_unused {
                        let dot_center =
                            egui::pos2(response.rect.min.x + 14.0, response.rect.center().y);
                        ui.painter().circle_filled(
                            dot_center,
                            6.5,
                            Color32::from_rgba_unmultiplied(0, 197, 175, 45),
                        );
                        ui.painter().circle_filled(dot_center, 4.0, COR_CIANO);
                    }

                    let estado = if is_selected {
                        "selecionado"
                    } else if is_unused {
                        "não utilizado"
                    } else {
                        "configurado"
                    };
                    registrar_leitura_ui(
                        ui,
                        &response,
                        format!("Perfil {}, {}", self.perfis[idx].nome, estado),
                    );

                    if response.clicked() {
                        self.aba_atual = MenuTab::Profiles;
                        self.trocar_perfil(idx);
                        response.scroll_to_me(Some(Align::Center));
                    }
                }

                ui.add_space(2.0);
                ui.scope(|ui| {
                    let widgets = &mut ui.visuals_mut().widgets;
                    widgets.inactive.bg_fill = COR_FUNDO_JANELA;
                    widgets.inactive.weak_bg_fill = COR_FUNDO_JANELA;
                    widgets.inactive.fg_stroke = Stroke::new(1.5, COR_BRANCO);
                    widgets.hovered.fg_stroke = Stroke::new(2.0, Color32::WHITE);
                    widgets.active.fg_stroke = Stroke::new(2.0, Color32::WHITE);

                    let new_btn = ui.add_sized(
                        [full_width, 34.0],
                        egui::Button::new("+ Novo Perfil").rounding(Rounding::same(5.0)),
                    );
                    registrar_leitura_ui(ui, &new_btn, "Botão Criar novo perfil");
                    if new_btn.clicked() {
                        self.adicionar_novo_perfil();
                        new_btn.scroll_to_me(Some(Align::Center));
                    }
                });
            });

        // Bottom-up footer stack with consistent spacing and rounded buttons.
        sidebar_ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 5.0;
            let full_width = sidebar_inner.width();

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
                egui::Button::image_and_text(img, "Configurações")
                    .rounding(Rounding::same(5.0))
                    .selected(settings_selected)
            } else {
                egui::Button::new("Configurações")
                    .rounding(Rounding::same(5.0))
                    .selected(settings_selected)
            };

            let settings_resp = ui.add_sized([full_width, 34.0], settings_button);
            if settings_selected && should_claim_initial_focus {
                settings_resp.request_focus();
                ui.ctx().request_repaint();
            }
            registrar_leitura_ui(
                ui,
                &settings_resp,
                format!(
                    "Aba Configurações{}",
                    if settings_selected {
                        ", selecionada"
                    } else {
                        ""
                    }
                ),
            );
            if settings_resp.clicked() {
                self.aba_atual = MenuTab::Settings;
                self.editando_nome_perfil = false;
                self.editando_cards_perfil = false;
                self.limpar_estado_arraste();
                self.confirmando_exclusao_perfil = false;
            }

            let guide_selected = self.aba_atual == MenuTab::Guide;
            let guide_button = if let Some(img) = self.icones.imagem(Icone::Guia, 15.0, COR_BRANCO)
            {
                egui::Button::image_and_text(img, "Guia")
                    .rounding(Rounding::same(5.0))
                    .selected(guide_selected)
            } else {
                egui::Button::new("Guia")
                    .rounding(Rounding::same(5.0))
                    .selected(guide_selected)
            };

            let guide_resp = ui.add_sized([full_width, 34.0], guide_button);
            if guide_selected && should_claim_initial_focus {
                guide_resp.request_focus();
                ui.ctx().request_repaint();
            }
            registrar_leitura_ui(
                ui,
                &guide_resp,
                format!(
                    "Aba Guia{}",
                    if guide_selected { ", selecionada" } else { "" }
                ),
            );
            if guide_resp.clicked() {
                self.aba_atual = MenuTab::Guide;
                self.editando_nome_perfil = false;
                self.editando_cards_perfil = false;
                self.limpar_estado_arraste();
                self.confirmando_exclusao_perfil = false;
            }

            ui.add_space(2.0);
            ui.separator();
            ui.add_space(2.0);

            self.render_sidebar_profile_actions(ui, full_width);
        });
    }

    /// Renders the Edit Cards, Rename Profile, and Delete Profile action buttons
    /// with balanced spacing directly above the Guide tab.
    fn render_sidebar_profile_actions(&mut self, ui: &mut Ui, available_width: f32) {
        let spacing = 6.0;
        let button_width = ((available_width - spacing * 2.0) / 3.0).max(32.0);
        let button_size = Vec2::new(button_width, 32.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;

            // 1. Toggle Card Layout Editing
            let edit_tooltip = if self.editando_cards_perfil {
                "Concluir organização dos módulos"
            } else {
                "Organizar módulos do perfil"
            };
            let mut edit_btn = if let Some(img) =
                self.icones.imagem(Icone::EditarCards, 15.0, Color32::WHITE)
            {
                egui::Button::image(img)
                    .rounding(Rounding::same(5.0))
                    .min_size(button_size)
            } else {
                egui::Button::new("Editar")
                    .rounding(Rounding::same(5.0))
                    .min_size(button_size)
            };
            if self.editando_cards_perfil {
                edit_btn = edit_btn.fill(COR_DESTAQUE_AZUL);
            }
            let edit_resp = ui.add(edit_btn).on_hover_text(edit_tooltip);
            registrar_leitura_ui(ui, &edit_resp, format!("Botão {}", edit_tooltip));
            if edit_resp.clicked() {
                self.aba_atual = MenuTab::Profiles;
                self.editando_cards_perfil = !self.editando_cards_perfil;
                if !self.editando_cards_perfil {
                    self.limpar_estado_arraste();
                }
            }

            // 2. Rename Active Profile
            let mut rename_btn =
                if let Some(img) = self.icones.imagem(Icone::Renomear, 15.0, Color32::WHITE) {
                    egui::Button::image(img)
                        .rounding(Rounding::same(5.0))
                        .min_size(button_size)
                } else {
                    egui::Button::new("Renomear")
                        .rounding(Rounding::same(5.0))
                        .min_size(button_size)
                };
            if self.editando_nome_perfil {
                rename_btn = rename_btn.fill(COR_DESTAQUE_AZUL);
            }
            let rename_resp = ui.add(rename_btn).on_hover_text("Renomear perfil atual");
            registrar_leitura_ui(ui, &rename_resp, "Botão Renomear perfil atual");
            if rename_resp.clicked() {
                self.aba_atual = MenuTab::Profiles;
                self.editando_nome_perfil = !self.editando_nome_perfil;
            }

            // 3. Delete Active Profile
            let can_delete = self.perfis.len() > 1;
            let delete_tint = if can_delete {
                COR_BRANCO
            } else {
                Color32::from_gray(110)
            };
            let delete_btn =
                if let Some(img) = self.icones.imagem(Icone::Remover, 15.0, delete_tint) {
                    egui::Button::image(img)
                        .rounding(Rounding::same(5.0))
                        .min_size(button_size)
                } else {
                    egui::Button::new("Excluir")
                        .rounding(Rounding::same(5.0))
                        .min_size(button_size)
                };
            let delete_tooltip = if can_delete {
                "Excluir perfil atual"
            } else {
                "Você não pode excluir seu último perfil."
            };
            let delete_resp = ui
                .add_enabled(can_delete, delete_btn)
                .on_hover_text(delete_tooltip);
            registrar_leitura_ui(ui, &delete_resp, format!("Botão {}", delete_tooltip));
            if delete_resp.clicked() {
                self.confirmando_exclusao_perfil = true;
            }
        });
    }

    /// Renders the right content pane header and scrollable tab body.
    pub(super) fn render_content_area(&mut self, ui: &mut Ui, ctx: &Context, content_rect: Rect) {
        let content_inner = Rect::from_min_max(
            egui::pos2(content_rect.min.x + 22.0, content_rect.min.y + 18.0),
            egui::pos2(content_rect.max.x - 18.0, content_rect.max.y - 16.0),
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

    /// Renders the top content header featuring the active tab/profile title,
    /// the master toggle switch (active by default), and window minimize/close actions.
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
                                RichText::new("Guia")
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
                        let close_resp = self.icones.botao_icone(
                            ui,
                            Icone::Fechar,
                            14.0,
                            COR_BRANCO,
                            "Fechar",
                            "Fechar Overlay",
                        );
                        registrar_leitura_ui(ui, &close_resp, "Botão Fechar overlay");
                        if close_resp.clicked() {
                            self.deve_fechar = true;
                        }

                        let min_resp = self.icones.botao_icone(
                            ui,
                            Icone::Minimizar,
                            14.0,
                            Color32::WHITE,
                            "Minimizar",
                            "Minimizar Menu",
                        );
                        registrar_leitura_ui(
                            ui,
                            &min_resp,
                            "Botão Minimizar menu, atalho Shift mais F11",
                        );
                        if min_resp.clicked() {
                            self.modo_menu_interativo = false;
                        }

                        ui.add_space(10.0);

                        let mut master_on = self.config.overlay_ativo;
                        let master_tip = if master_on {
                            "Desligar todos os recursos ativos"
                        } else {
                            "Ligar os recursos ativos"
                        };

                        let master_resp =
                            toggle_switch_master(ui, &mut master_on).on_hover_text(master_tip);
                        registrar_leitura_ui(
                            ui,
                            &master_resp,
                            format!(
                                "Interruptor geral do overlay, {}",
                                if master_on { "ligado" } else { "desligado" }
                            ),
                        );
                        if master_resp.changed() {
                            self.toggle_all_modules();
                        }

                        ui.label(
                            RichText::new(if master_on {
                                "Ligado"
                            } else {
                                "Desligado"
                            })
                            .size(13.0)
                            .color(COR_BRANCO),
                        );
                    });
                });
            });
    }

    /// Renders a thin vertical cyan accent rectangle alongside the active profile title,
    /// switching to an inline text editor at the top of the profile when renaming.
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
                    registrar_leitura_ui(
                        ui,
                        &editor,
                        format!("Campo de texto Nome do perfil: {}", profile.nome),
                    );

                    let save_resp = self.icones.botao_icone(
                        ui,
                        Icone::Salvar,
                        14.0,
                        COR_BRANCO,
                        "Salvar",
                        "Salvar nome do perfil",
                    );
                    registrar_leitura_ui(ui, &save_resp, "Botão Salvar nome do perfil");

                    let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let escape_pressed = ui.input(|i| i.key_pressed(egui::Key::Escape));

                    if save_resp.clicked() || enter_pressed || escape_pressed {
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