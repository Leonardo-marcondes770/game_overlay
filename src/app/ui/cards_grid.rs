//! Two-column responsive module card grid with drag-and-drop and keyboard reordering,
//! external bottom drag handles, locked card controls in edit mode, and white
//! card outlines.

use egui::{
    Align, Align2, Color32, Context, CursorIcon, Frame, Id, Layout, Margin, Order, Rect,
    RichText, Rounding, Sense, Stroke, Ui, Vec2,
};

use super::{
    COR_ALCA_NORMAL, COR_BORDA_EDICAO, COR_PREVIEW_BORDA, COR_SLOT_DESTINO_BORDA,
    COR_SLOT_DESTINO_FUNDO, COR_TEXTO_SECUNDARIO, COR_TEXTO_SUAVE,
};
use crate::app::theme::{
    enfileirar_fala_ui, frame_card, frame_card_estado, registrar_leitura_ui, COR_BRANCO,
    COR_FUNDO_JANELA, COR_FUNDO_SIDEBAR, COR_PERIGO,
};
use crate::app::{CardFuncao, GhostOverlayApp, Icone};

impl GhostOverlayApp {
    /// Renders the active profile's module grid and applies live filter updates.
    pub(super) fn renderizar_aba_perfis(&mut self, ui: &mut Ui, ctx: &Context) {
        let active_cards = self
            .perfis
            .get(self.perfil_atual)
            .map(|p| p.cards_ativos.clone())
            .unwrap_or_else(|| CardFuncao::todos().to_vec());

        if self.editando_cards_perfil {
            self.render_card_edit_panel(ui, &active_cards);
            ui.add_space(14.0);
        }

        if active_cards.is_empty() {
            frame_card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label("Nenhum módulo ativo neste perfil.");
                ui.add_space(6.0);
                let restore_resp = self.icones.botao_icone_texto(
                    ui,
                    Icone::Reset,
                    14.0,
                    COR_BRANCO,
                    "Restaurar Módulos Padrão",
                );
                registrar_leitura_ui(ui, &restore_resp, "Botão Restaurar Módulos Padrão");
                if restore_resp.clicked() {
                    self.restaurar_ordem_cards_perfil();
                }
            });
            return;
        }

        let mut display_cards = active_cards;
        if self.editando_cards_perfil {
            if let Some(source_card) = self.card_arrastando {
                if let Some(source_idx) = display_cards.iter().position(|&c| c == source_card) {
                    let max_idx = display_cards.len().saturating_sub(1);
                    let target_idx = self.card_destino_preview.unwrap_or(source_idx).min(max_idx);
                    if source_idx != target_idx {
                        let item = display_cards.remove(source_idx);
                        display_cards.insert(target_idx, item);
                    }
                }
            }
        }

        let column_gap = 18.0;
        let card_gap = 14.0;
        let total_width = ui.available_width().max(260.0);
        let card_count = display_cards.len();
        let mut video_changed = false;
        let mut slot_rects: Vec<(usize, Rect)> = Vec::with_capacity(card_count);

        if total_width >= 710.0 {
            let column_width = ((total_width - column_gap) / 2.0).floor();
            let midpoint = card_count.div_ceil(2);

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = column_gap;

                ui.vertical(|ui| {
                    ui.set_width(column_width);
                    for (slot_idx, &card_type) in display_cards[..midpoint].iter().enumerate() {
                        if slot_idx > 0 {
                            ui.add_space(card_gap);
                        }
                        let rect = self.render_slot_or_placeholder(
                            ui,
                            ctx,
                            card_type,
                            slot_idx,
                            card_count,
                            &mut video_changed,
                        );
                        slot_rects.push((slot_idx, rect));
                    }
                });

                ui.vertical(|ui| {
                    ui.set_width(column_width);
                    for (offset, &card_type) in display_cards[midpoint..].iter().enumerate() {
                        let slot_idx = midpoint + offset;
                        if offset > 0 {
                            ui.add_space(card_gap);
                        }
                        let rect = self.render_slot_or_placeholder(
                            ui,
                            ctx,
                            card_type,
                            slot_idx,
                            card_count,
                            &mut video_changed,
                        );
                        slot_rects.push((slot_idx, rect));
                    }
                });
            });
        } else {
            for (slot_idx, &card_type) in display_cards.iter().enumerate() {
                if slot_idx > 0 {
                    ui.add_space(card_gap);
                }
                let rect = self.render_slot_or_placeholder(
                    ui,
                    ctx,
                    card_type,
                    slot_idx,
                    card_count,
                    &mut video_changed,
                );
                slot_rects.push((slot_idx, rect));
            }
        }

        if let Some(source_card) = self.card_arrastando {
            self.process_drag_and_drop_feedback(ctx, source_card, &slot_rects);
        }

        if video_changed {
            self.config.aplicar_filtros_visuais();
            self.salvar_estado_no_perfil_atual();
        }
    }

    /// Renders the banner displayed when card layout editing is active, allowing
    /// the user to restore defaults or re-add hidden modules.
    fn render_card_edit_panel(&mut self, ui: &mut Ui, active_cards: &[CardFuncao]) {
        let available_cards: Vec<CardFuncao> = CardFuncao::todos()
            .iter()
            .copied()
            .filter(|c| !active_cards.contains(c))
            .collect();

        Frame::none()
            .fill(COR_FUNDO_SIDEBAR)
            .rounding(8.0)
            .stroke(Stroke::new(1.0, COR_BORDA_EDICAO))
            .inner_margin(Margin::same(14.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Organização dos Módulos")
                            .color(COR_TEXTO_SUAVE)
                            .strong(),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let reset_resp = self
                            .icones
                            .botao_icone_texto(
                                ui,
                                Icone::Reset,
                                13.0,
                                COR_TEXTO_SUAVE,
                                "Restaurar Padrão",
                            )
                            .on_hover_text("Reativa todos os módulos na ordem original");
                        registrar_leitura_ui(
                            ui,
                            &reset_resp,
                            "Botão Restaurar ordem padrão dos módulos",
                        );
                        if reset_resp.clicked() {
                            self.restaurar_ordem_cards_perfil();
                        }
                    });
                });

                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Arraste um card ou use os botões Mover antes/depois na barra inferior para reordenar.",
                    )
                    .color(COR_TEXTO_SECUNDARIO)
                    .size(12.5),
                );

                if !available_cards.is_empty() {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Adicionar módulos ocultos:")
                            .color(COR_TEXTO_SUAVE)
                            .size(12.5),
                    );
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for card in available_cards {
                            let button = egui::Button::new(
                                RichText::new(format!("+ {}", card.titulo())).color(COR_TEXTO_SUAVE),
                            )
                            .fill(COR_FUNDO_JANELA)
                            .stroke(Stroke::new(1.0, COR_BORDA_EDICAO));

                            let add_resp = ui.add(button);
                            registrar_leitura_ui(
                                ui,
                                &add_resp,
                                format!("Botão Adicionar módulo oculto {}", card.titulo()),
                            );
                            if add_resp.clicked() {
                                self.adicionar_card_perfil(card);
                            }
                        }
                    });
                }
            });
    }

    /// Renders either the drop target placeholder (when dragging) or the interactive card slot.
    fn render_slot_or_placeholder(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        card_type: CardFuncao,
        slot_idx: usize,
        total_cards: usize,
        video_changed: &mut bool,
    ) -> Rect {
        if self.editando_cards_perfil && self.card_arrastando == Some(card_type) {
            self.draw_drag_placeholder_slot(ui, card_type)
        } else {
            self.draw_card_slot(ui, ctx, card_type, slot_idx, total_cards, video_changed)
        }
    }

    /// Draws the drop target placeholder matching the dragged slot's height.
    fn draw_drag_placeholder_slot(&self, ui: &mut Ui, card_type: CardFuncao) -> Rect {
        let height = self.card_arrastando_altura.max(100.0);
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

        let painter = ui.painter();
        painter.rect_filled(rect, Rounding::same(8.0), COR_SLOT_DESTINO_FUNDO);
        painter.rect_stroke(
            rect,
            Rounding::same(8.0),
            Stroke::new(1.5, COR_SLOT_DESTINO_BORDA),
        );

        let center = rect.center();
        painter.text(
            egui::pos2(center.x, center.y - 11.0),
            Align2::CENTER_CENTER,
            "Soltar",
            egui::FontId::proportional(13.5),
            COR_TEXTO_SUAVE,
        );
        painter.text(
            egui::pos2(center.x, center.y + 11.0),
            Align2::CENTER_CENTER,
            card_type.titulo(),
            egui::FontId::proportional(12.5),
            COR_TEXTO_SECUNDARIO,
        );

        rect
    }

    /// Draws a single module card. In edit/move mode:
    /// - Wraps the card in a white border and disables internal card controls.
    /// - Places the "Arraste para mover" handle bar outside and below the card.
    /// - Provides keyboard-focusable move up/down buttons alongside the delete button.
    fn draw_card_slot(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        card_type: CardFuncao,
        slot_index: usize,
        total_cards: usize,
        video_changed: &mut bool,
    ) -> Rect {
        ui.push_id(card_type as usize, |ui| {
            let mut card =
                frame_card_estado(self.config.overlay_ativo, self.is_module_active(card_type));
            if self.editando_cards_perfil {
                card = card.stroke(Stroke::new(1.5, Color32::WHITE));
            }

            let frame_response = card.show(ui, |ui| {
                ui.set_width(ui.available_width());

                // Disable internal card controls while move mode is active.
                ui.add_enabled_ui(!self.editando_cards_perfil, |ui| {
                    self.desenhar_conteudo_card(ui, ctx, card_type, video_changed);
                });
            });

            let card_rect = frame_response.response.rect;
            let mut slot_bottom = card_rect.max.y;

            if self.editando_cards_perfil {
                ui.add_space(6.0);

                let mut drag_handle_rect = Rect::NOTHING;

                let footer_bar = Frame::none()
                    .fill(COR_ALCA_NORMAL)
                    .rounding(Rounding::same(4.0))
                    .inner_margin(Margin::symmetric(8.0, 5.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let bar_rect = ui.available_rect_before_wrap();

                            let (grip_rect, _) =
                                ui.allocate_exact_size(Vec2::new(14.0, 22.0), Sense::hover());
                            let gx = grip_rect.min.x + 3.0;
                            let gy = grip_rect.center().y;
                            for dx in [0.0, 5.0] {
                                for dy in [-4.0, 0.0, 4.0] {
                                    ui.painter().circle_filled(
                                        egui::pos2(gx + dx, gy + dy),
                                        1.2,
                                        COR_TEXTO_SECUNDARIO,
                                    );
                                }
                            }

                            let label_resp = ui.label(
                                RichText::new("Arraste para mover")
                                    .color(COR_TEXTO_SECUNDARIO)
                                    .size(12.5),
                            );
                            let left_min_end = label_resp.rect.max.x;
                            let mut buttons_left_x = bar_rect.max.x;

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let delete_btn = if let Some(img) =
                                    self.icones.imagem(Icone::Remover, 13.0, Color32::WHITE)
                                {
                                    egui::Button::image(img)
                                        .fill(COR_PERIGO)
                                        .rounding(Rounding::same(4.0))
                                        .min_size(Vec2::new(26.0, 22.0))
                                } else {
                                    egui::Button::new(RichText::new("X").color(Color32::WHITE))
                                        .fill(COR_PERIGO)
                                        .rounding(Rounding::same(4.0))
                                        .min_size(Vec2::new(26.0, 22.0))
                                };

                                let del_resp = ui
                                    .add(delete_btn)
                                    .on_hover_text("Ocultar e desativar este módulo neste perfil");
                                registrar_leitura_ui(
                                    ui,
                                    &del_resp,
                                    format!("Botão Ocultar módulo {}", card_type.titulo()),
                                );
                                if del_resp.clicked() {
                                    self.remover_card_perfil(card_type);
                                }

                                let can_move_down = slot_index + 1 < total_cards;
                                let down_tint = if can_move_down {
                                    Color32::WHITE
                                } else {
                                    Color32::from_gray(130)
                                };
                                let down_btn = if let Some(img) =
                                    self.icones.imagem(Icone::SetaBaixo, 13.0, down_tint)
                                {
                                    egui::Button::image(img)
                                        .rounding(Rounding::same(4.0))
                                        .min_size(Vec2::new(26.0, 22.0))
                                } else {
                                    egui::Button::new(
                                        RichText::new("v").color(down_tint).size(12.0),
                                    )
                                    .rounding(Rounding::same(4.0))
                                    .min_size(Vec2::new(26.0, 22.0))
                                };
                                let down_resp = ui
                                    .add_enabled(can_move_down, down_btn)
                                    .on_hover_text("Mover módulo para depois");
                                registrar_leitura_ui(
                                    ui,
                                    &down_resp,
                                    format!("Botão Mover {} para depois", card_type.titulo()),
                                );
                                if down_resp.clicked() && can_move_down {
                                    self.reordenar_card_perfil(card_type, slot_index + 1);
                                    self.salvar_estado_no_perfil_atual();
                                    enfileirar_fala_ui(
                                        ctx,
                                        format!(
                                            "{} movido para posição {}",
                                            card_type.titulo(),
                                            slot_index + 2
                                        ),
                                    );
                                }

                                let can_move_up = slot_index > 0;
                                let up_tint = if can_move_up {
                                    Color32::WHITE
                                } else {
                                    Color32::from_gray(130)
                                };
                                let up_btn = if let Some(img) =
                                    self.icones.imagem(Icone::SetaCima, 13.0, up_tint)
                                {
                                    egui::Button::image(img)
                                        .rounding(Rounding::same(4.0))
                                        .min_size(Vec2::new(26.0, 22.0))
                                } else {
                                    egui::Button::new(
                                        RichText::new("^").color(up_tint).size(12.0),
                                    )
                                    .rounding(Rounding::same(4.0))
                                    .min_size(Vec2::new(26.0, 22.0))
                                };
                                let up_resp = ui
                                    .add_enabled(can_move_up, up_btn)
                                    .on_hover_text("Mover módulo para antes");
                                registrar_leitura_ui(
                                    ui,
                                    &up_resp,
                                    format!("Botão Mover {} para antes", card_type.titulo()),
                                );
                                if up_resp.clicked() && can_move_up {
                                    self.reordenar_card_perfil(card_type, slot_index - 1);
                                    self.salvar_estado_no_perfil_atual();
                                    enfileirar_fala_ui(
                                        ctx,
                                        format!(
                                            "{} movido para posição {}",
                                            card_type.titulo(),
                                            slot_index
                                        ),
                                    );
                                }

                                buttons_left_x = up_resp.rect.min.x;
                            });

                            let drag_right = (buttons_left_x - 6.0).max(left_min_end);
                            drag_handle_rect = Rect::from_min_max(
                                bar_rect.min,
                                egui::pos2(drag_right, bar_rect.max.y),
                            );
                        });
                    });

                slot_bottom = footer_bar.response.rect.max.y;

                let drag_body = ui.interact(
                    card_rect,
                    Id::new(("drag_card_body", card_type as usize)),
                    Sense::drag(),
                );
                let drag_footer = ui.interact(
                    drag_handle_rect,
                    Id::new(("drag_card_footer", card_type as usize)),
                    Sense::drag(),
                );

                let hovered = drag_body.hovered() || drag_footer.hovered();
                let started = drag_body.drag_started() || drag_footer.drag_started();

                if hovered && self.card_arrastando.is_none() {
                    ctx.set_cursor_icon(CursorIcon::Grab);
                    ui.painter().rect_stroke(
                        card_rect,
                        Rounding::same(8.0),
                        Stroke::new(2.0, Color32::WHITE),
                    );
                }

                if started {
                    self.card_arrastando = Some(card_type);
                    self.card_destino_preview = Some(slot_index);
                    self.card_arrastando_altura =
                        (slot_bottom - card_rect.min.y).max(card_rect.height());
                }
            }

            Rect::from_min_max(card_rect.min, egui::pos2(card_rect.max.x, slot_bottom))
        })
        .inner
    }

    /// Tracks pointer coordinates during an active drag operation, renders the
    /// floating tooltip preview, and commits the new card order on release.
    fn process_drag_and_drop_feedback(
        &mut self,
        ctx: &Context,
        source_card: CardFuncao,
        slot_rects: &[(usize, Rect)],
    ) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.limpar_estado_arraste();
            return;
        }

        ctx.set_cursor_icon(CursorIcon::Grabbing);

        let pointer_pos = ctx.input(|i| {
            i.pointer
                .interact_pos()
                .or_else(|| i.pointer.hover_pos())
        });

        if let Some(pos) = pointer_pos {
            let mut hovered_slot: Option<usize> = None;
            for &(slot_idx, rect) in slot_rects {
                if rect.contains(pos) {
                    hovered_slot = Some(slot_idx);
                    break;
                }
            }

            if hovered_slot.is_none() {
                if let Some(&(nearest_idx, nearest_rect)) = slot_rects.iter().min_by(|a, b| {
                    let da = a.1.center().distance_sq(pos);
                    let db = b.1.center().distance_sq(pos);
                    da.total_cmp(&db)
                }) {
                    if nearest_rect.expand(48.0).contains(pos) {
                        hovered_slot = Some(nearest_idx);
                    }
                }
            }

            if let Some(new_slot) = hovered_slot {
                self.card_destino_preview = Some(new_slot);
            }

            egui::Area::new(Id::new("drag_preview_card"))
                .order(Order::Tooltip)
                .interactable(false)
                .fixed_pos(egui::pos2(pos.x + 16.0, pos.y + 14.0))
                .show(ctx, |ui| {
                    Frame::none()
                        .fill(COR_FUNDO_SIDEBAR)
                        .rounding(8.0)
                        .stroke(Stroke::new(1.5, COR_PREVIEW_BORDA))
                        .inner_margin(Margin::symmetric(14.0, 10.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(source_card.titulo())
                                    .color(COR_TEXTO_SUAVE)
                                    .strong(),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new("Mover")
                                    .color(COR_TEXTO_SECUNDARIO)
                                    .size(12.0),
                            );
                        });
                });
        }

        if ctx.input(|i| i.pointer.any_released()) {
            if let Some(target_idx) = self.card_destino_preview {
                self.reordenar_card_perfil(source_card, target_idx);
                self.salvar_estado_no_perfil_atual();
            }
            self.limpar_estado_arraste();
        }
    }
}