mod cards_content;
mod cards_grid;
mod navigation;

use egui::{
    Align2, Color32, Context, CursorIcon, Frame, Id, Key, Margin, Order, Pos2, Rect, RichText,
    Rounding, Sense, Stroke, Ui, Vec2,
};

use crate::app::theme::{
    enfileirar_fala_ui, frame_janela, registrar_leitura_ui, COR_BRANCO,
    COR_DESTAQUE_AZUL, COR_FUNDO_SIDEBAR, COR_PERIGO,
};
use crate::app::GhostOverlayApp;

// Shared card-editing palette used across UI submodules.
pub(super) const COR_BORDA_EDICAO: Color32 = Color32::from_rgb(68, 86, 104);
pub(super) const COR_ALCA_NORMAL: Color32 = Color32::from_rgb(28, 38, 49);
pub(super) const COR_TEXTO_SUAVE: Color32 = Color32::from_rgb(212, 220, 228);
pub(super) const COR_TEXTO_SECUNDARIO: Color32 = Color32::from_rgb(154, 168, 182);
pub(super) const COR_SLOT_DESTINO_FUNDO: Color32 = Color32::from_rgba_premultiplied(13, 22, 27, 95);
pub(super) const COR_SLOT_DESTINO_BORDA: Color32 = Color32::from_rgb(92, 138, 152);
pub(super) const COR_PREVIEW_BORDA: Color32 = Color32::from_rgb(104, 152, 166);

const ALTURA_BARRA_TITULO: f32 = 32.0;
const LARGURA_BOTAO_JANELA: f32 = 42.0;

/// Computes the primary display bounds in `egui` logical points, accounting for
/// multi-monitor virtual desktop offsets and DPI scaling.
fn primary_monitor_rect(ctx: &Context) -> Rect {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    };

    let pixels_per_point = ctx.pixels_per_point().max(0.1);
    unsafe {
        let virtual_x = GetSystemMetrics(SM_XVIRTUALSCREEN) as f32;
        let virtual_y = GetSystemMetrics(SM_YVIRTUALSCREEN) as f32;
        let primary_width = GetSystemMetrics(SM_CXSCREEN) as f32;
        let primary_height = GetSystemMetrics(SM_CYSCREEN) as f32;

        if primary_width > 0.0 && primary_height > 0.0 {
            let min = egui::pos2(-virtual_x / pixels_per_point, -virtual_y / pixels_per_point);
            let size = egui::vec2(
                primary_width / pixels_per_point,
                primary_height / pixels_per_point,
            );
            Rect::from_min_size(min, size)
        } else {
            ctx.screen_rect()
        }
    }
}

impl GhostOverlayApp {
    /// Toggles between maximized (full primary monitor) and restored window bounds.
    fn alternar_maximizar_janela(&mut self, current_rect: Option<Rect>) {
        if self.janela_maximizada {
            self.janela_maximizada = false;
            self.restaurar_geometria_pendente = true;
        } else {
            if let Some(rect) = current_rect {
                self.rect_janela_restaurada = Some(rect);
            }
            self.janela_maximizada = true;
            self.restaurar_geometria_pendente = false;
        }
    }

    /// Renders the draggable, keyboard-accessible semi-transparent floating logo
    /// without background fill, border, or hover tooltip when minimized.
    pub(in crate::app) fn render_floating_logo(&mut self, ctx: &Context) {
        let monitor = primary_monitor_rect(ctx);
        let diameter = 48.0;

        let mut position = self
            .pos_logo_flutuante
            .unwrap_or_else(|| egui::pos2(monitor.min.x + 24.0, monitor.min.y + 24.0));

        egui::Area::new(Id::new("ghost_logo_flutuante"))
            .order(Order::Foreground)
            .fixed_pos(position)
            .show(ctx, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::splat(diameter), Sense::click_and_drag());

                if response.dragged() {
                    position += response.drag_delta();
                    position.x = position.x.clamp(monitor.min.x, monitor.max.x - diameter);
                    position.y = position.y.clamp(monitor.min.y, monitor.max.y - diameter);
                    self.pos_logo_flutuante = Some(position);
                } else if self.pos_logo_flutuante.is_none() {
                    self.pos_logo_flutuante = Some(position);
                }

                // Allow moving the floating logo with arrow keys when focused.
                if response.has_focus() {
                    let step = 16.0;
                    let mut delta = Vec2::ZERO;
                    if ctx.input(|i| i.key_pressed(Key::ArrowLeft)) {
                        delta.x -= step;
                    }
                    if ctx.input(|i| i.key_pressed(Key::ArrowRight)) {
                        delta.x += step;
                    }
                    if ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
                        delta.y -= step;
                    }
                    if ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
                        delta.y += step;
                    }
                    if delta != Vec2::ZERO {
                        position += delta;
                        position.x = position.x.clamp(monitor.min.x, monitor.max.x - diameter);
                        position.y = position.y.clamp(monitor.min.y, monitor.max.y - diameter);
                        self.pos_logo_flutuante = Some(position);
                    }
                }

                // Semi-transparent at rest (140/255 ≈ 55%), slightly more visible on hover/focus.
                let alpha = if response.hovered() || response.dragged() || response.has_focus() {
                    225
                } else {
                    140
                };
                let tint = Color32::from_white_alpha(alpha);

                if let Some(texture) = self
                    .floating_logo_texture
                    .as_ref()
                    .or(self.logo_texture.as_ref())
                {
                    egui::Image::new(texture).tint(tint).paint_at(ui, rect);
                } else {
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        "GO",
                        egui::FontId::proportional(18.0),
                        tint,
                    );
                }

                if response.clicked() {
                    self.modo_menu_interativo = true;
                }

                let atalho_menu = self.config.atalhos.abrir_fechar_overlay.descricao_falada();
                registrar_leitura_ui(
                    ui,
                    &response,
                    format!(
                        "Botão flutuante GhostOverlay. Pressione Enter ou {} para abrir o menu.",
                        atalho_menu
                    ),
                );
            });
    }

    /// Renders the main overlay window with a square desktop title bar (minimize,
    /// maximize/restore, close), left navigation sidebar, and right module area.
    pub(in crate::app) fn render_main_window(&mut self, ctx: &Context) {
        let screen_rect = ctx.screen_rect();
        if screen_rect.width() < 200.0 || screen_rect.height() < 200.0 {
            return;
        }

        let monitor = primary_monitor_rect(ctx);
        let initial_width = (monitor.width() * 0.80).clamp(1040.0, 1280.0);
        let initial_height = (monitor.height() * 0.80).clamp(640.0, 780.0);
        let initial_pos = egui::pos2(
            monitor.center().x - initial_width * 0.5,
            monitor.center().y - initial_height * 0.5,
        );

        let square_window_frame = frame_janela().rounding(Rounding::ZERO);

        let mut window = egui::Window::new("GhostOverlay_Principal")
            .title_bar(false)
            .resizable(!self.janela_maximizada)
            .collapsible(false)
            .movable(!self.janela_maximizada)
            .frame(square_window_frame)
            .default_pos(initial_pos)
            .default_size(Vec2::new(initial_width, initial_height))
            .min_size(Vec2::new(640.0, 460.0));

        if self.janela_maximizada {
            window = window
                .fixed_pos(monitor.min)
                .fixed_size(monitor.size());
        } else if self.restaurar_geometria_pendente {
            if let Some(restored) = self.rect_janela_restaurada {
                window = window
                    .current_pos(restored.min)
                    .fixed_size(restored.size());
            }
            self.restaurar_geometria_pendente = false;
        }

        let window_response = window.show(ctx, |ui| {
            let total_rect = ui.available_rect_before_wrap();
            ui.expand_to_include_rect(total_rect);

            let titlebar_rect = Rect::from_min_size(
                total_rect.min,
                egui::vec2(total_rect.width(), ALTURA_BARRA_TITULO),
            );
            self.render_square_titlebar(ui, ctx, titlebar_rect, total_rect);

            let body_rect = Rect::from_min_max(
                egui::pos2(total_rect.min.x, titlebar_rect.max.y),
                total_rect.max,
            );

            let sidebar_width = 185.0;
            let sidebar_rect = Rect::from_min_size(
                body_rect.min,
                egui::vec2(sidebar_width, body_rect.height()),
            );
            let content_rect = Rect::from_min_max(
                egui::pos2(body_rect.min.x + sidebar_width, body_rect.min.y),
                body_rect.max,
            );

            self.render_sidebar(ui, sidebar_rect);
            self.render_content_area(ui, ctx, content_rect);
        });

        let main_window_rect = window_response.as_ref().map(|r| r.response.rect);

        if !self.janela_maximizada
            && !self.confirmando_exclusao_perfil
            && !self.confirmando_restaurar_padroes
            && self.card_arrastando.is_none()
        {
            if let Some(win_rect) = main_window_rect {
                self.update_window_resize_cursor(ctx, win_rect);
            }
        }

        if self.confirmando_exclusao_perfil {
            self.render_delete_profile_popup(ctx, main_window_rect, monitor.center());
        } else if self.confirmando_restaurar_padroes {
            self.render_restore_defaults_popup(ctx, main_window_rect, monitor.center());
        }
    }

    /// Renders a square desktop-style top title bar with app title and
    /// Minimize, Maximize/Restore, and Close caption buttons.
    fn render_square_titlebar(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        titlebar_rect: Rect,
        window_rect: Rect,
    ) {
        ui.painter()
            .rect_filled(titlebar_rect, Rounding::ZERO, COR_FUNDO_SIDEBAR);

        let close_rect = Rect::from_min_size(
            egui::pos2(
                titlebar_rect.max.x - LARGURA_BOTAO_JANELA,
                titlebar_rect.min.y,
            ),
            egui::vec2(LARGURA_BOTAO_JANELA, ALTURA_BARRA_TITULO),
        );
        let max_rect = Rect::from_min_size(
            egui::pos2(
                close_rect.min.x - LARGURA_BOTAO_JANELA,
                titlebar_rect.min.y,
            ),
            egui::vec2(LARGURA_BOTAO_JANELA, ALTURA_BARRA_TITULO),
        );
        let min_rect = Rect::from_min_size(
            egui::pos2(
                max_rect.min.x - LARGURA_BOTAO_JANELA,
                titlebar_rect.min.y,
            ),
            egui::vec2(LARGURA_BOTAO_JANELA, ALTURA_BARRA_TITULO),
        );

        // Left draggable title strip (double-click toggles maximize/restore).
        let drag_rect = Rect::from_min_max(
            titlebar_rect.min,
            egui::pos2(min_rect.min.x, titlebar_rect.max.y),
        );
        let title_resp = ui.interact(
            drag_rect,
            Id::new("ghost_titlebar_drag"),
            Sense::click(),
        );
        if title_resp.double_clicked() {
            self.alternar_maximizar_janela(Some(window_rect));
        }

        ui.painter().text(
            egui::pos2(titlebar_rect.min.x + 12.0, titlebar_rect.center().y),
            Align2::LEFT_CENTER,
            "GhostOverlay",
            egui::FontId::proportional(13.0),
            COR_TEXTO_SUAVE,
        );

        // 1. Minimize button
        let min_resp = ui
            .interact(min_rect, Id::new("btn_janela_minimizar"), Sense::click())
            .on_hover_text("Minimizar janela");
        if min_resp.hovered() || min_resp.has_focus() {
            ui.painter().rect_filled(
                min_rect,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            );
        }
        let mc = min_rect.center();
        ui.painter().line_segment(
            [egui::pos2(mc.x - 5.0, mc.y), egui::pos2(mc.x + 5.0, mc.y)],
            Stroke::new(1.3, Color32::WHITE),
        );
        registrar_leitura_ui(ui, &min_resp, "Botão Minimizar janela");
        if min_resp.clicked() {
            self.modo_menu_interativo = false;
            if self.config.leitor_overlay_ativo {
                enfileirar_fala_ui(ctx, "Janela minimizada");
            }
        }

        // 2. Maximize / Restore button
        let max_label = if self.janela_maximizada {
            "Restaurar tamanho da janela"
        } else {
            "Maximizar janela"
        };
        let max_resp = ui
            .interact(max_rect, Id::new("btn_janela_maximizar"), Sense::click())
            .on_hover_text(max_label);
        if max_resp.hovered() || max_resp.has_focus() {
            ui.painter().rect_filled(
                max_rect,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            );
        }
        let xc = max_rect.center();
        let icon_stroke = Stroke::new(1.2, Color32::WHITE);
        if self.janela_maximizada {
            let back_sq =
                Rect::from_center_size(egui::pos2(xc.x + 1.5, xc.y - 1.5), Vec2::splat(8.0));
            let front_sq =
                Rect::from_center_size(egui::pos2(xc.x - 1.5, xc.y + 1.5), Vec2::splat(8.0));
            ui.painter().rect_stroke(back_sq, Rounding::ZERO, icon_stroke);
            ui.painter()
                .rect_filled(front_sq, Rounding::ZERO, COR_FUNDO_SIDEBAR);
            ui.painter()
                .rect_stroke(front_sq, Rounding::ZERO, icon_stroke);
        } else {
            let sq = Rect::from_center_size(xc, Vec2::splat(9.5));
            ui.painter().rect_stroke(sq, Rounding::ZERO, icon_stroke);
        }
        registrar_leitura_ui(ui, &max_resp, format!("Botão {}", max_label));
        if max_resp.clicked() {
            self.alternar_maximizar_janela(Some(window_rect));
            if self.config.leitor_overlay_ativo {
                let fala = if self.janela_maximizada {
                    "Janela maximizada"
                } else {
                    "Janela restaurada"
                };
                enfileirar_fala_ui(ctx, fala);
            }
        }

        // 3. Close button
        let close_resp = ui
            .interact(close_rect, Id::new("btn_janela_fechar"), Sense::click())
            .on_hover_text("Fechar aplicativo");
        if close_resp.hovered() || close_resp.has_focus() {
            ui.painter()
                .rect_filled(close_rect, Rounding::ZERO, COR_PERIGO);
        }
        let cc = close_rect.center();
        let close_stroke = Stroke::new(1.3, Color32::WHITE);
        ui.painter().line_segment(
            [
                egui::pos2(cc.x - 4.5, cc.y - 4.5),
                egui::pos2(cc.x + 4.5, cc.y + 4.5),
            ],
            close_stroke,
        );
        ui.painter().line_segment(
            [
                egui::pos2(cc.x + 4.5, cc.y - 4.5),
                egui::pos2(cc.x - 4.5, cc.y + 4.5),
            ],
            close_stroke,
        );
        registrar_leitura_ui(ui, &close_resp, "Botão Fechar aplicativo");
        if close_resp.clicked() {
            self.deve_fechar = true;
        }

        ui.advance_cursor_after_rect(titlebar_rect);
    }

    /// Updates the pointer icon when hovering near window edges or corners
    /// to provide clear resize affordances on the frameless overlay window.
    fn update_window_resize_cursor(&self, ctx: &Context, win_rect: Rect) {
        let Some(pointer_pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };

        let over_top_controls = pointer_pos.y <= win_rect.min.y + ALTURA_BARRA_TITULO
            && pointer_pos.x >= win_rect.max.x - (LARGURA_BOTAO_JANELA * 3.0 + 4.0);

        if !win_rect.contains(pointer_pos) || over_top_controls {
            return;
        }

        let edge_margin = 10.0;
        let on_left = (pointer_pos.x - win_rect.min.x) <= edge_margin;
        let on_right = (win_rect.max.x - pointer_pos.x) <= edge_margin;
        let on_top = (pointer_pos.y - win_rect.min.y) <= edge_margin;
        let on_bottom = (win_rect.max.y - pointer_pos.y) <= edge_margin;

        let cursor = match (on_left, on_right, on_top, on_bottom) {
            (true, _, true, _) | (_, true, _, true) => Some(CursorIcon::ResizeNwSe),
            (_, true, true, _) | (true, _, _, true) => Some(CursorIcon::ResizeNeSw),
            (true, _, _, _) | (_, true, _, _) => Some(CursorIcon::ResizeHorizontal),
            (_, _, true, _) | (_, _, _, true) => Some(CursorIcon::ResizeVertical),
            _ => None,
        };

        if let Some(icon) = cursor {
            ctx.set_cursor_icon(icon);
        }
    }

    /// Renders a modal confirmation dialog before permanently deleting the active profile.
    fn render_delete_profile_popup(
        &mut self,
        ctx: &Context,
        main_window_rect: Option<Rect>,
        screen_center: Pos2,
    ) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.confirmando_exclusao_perfil = false;
            return;
        }

        if let Some(rect) = main_window_rect {
            egui::Area::new(Id::new("backdrop_excluir_perfil"))
                .order(Order::Middle)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    let (response, painter) = ui.allocate_painter(rect.size(), Sense::click());
                    painter.rect_filled(
                        rect,
                        Rounding::ZERO,
                        Color32::from_black_alpha(150),
                    );
                    if response.clicked() {
                        self.confirmando_exclusao_perfil = false;
                    }
                });
        }

        let profile_name = self
            .perfis
            .get(self.perfil_atual)
            .map(|p| p.nome.clone())
            .unwrap_or_else(|| "Perfil".to_string());

        let popup_frame = Frame::none()
            .fill(COR_FUNDO_SIDEBAR)
            .rounding(Rounding::same(8.0))
            .stroke(Stroke::new(1.5, COR_BRANCO))
            .inner_margin(Margin::same(20.0));

        egui::Window::new("Popup_Excluir_Perfil")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .movable(false)
            .auto_sized()
            .order(Order::Foreground)
            .pivot(Align2::CENTER_CENTER)
            .fixed_pos(screen_center)
            .frame(popup_frame)
            .show(ctx, |ui| {
                ui.heading(RichText::new("Excluir Perfil").color(Color32::WHITE).strong());
                ui.add_space(8.0);

                ui.label(format!("Deseja excluir \"{}\"?", profile_name));
                ui.add_space(16.0);

                ui.horizontal(|ui| {
                    let delete_button = egui::Button::new(
                        RichText::new("Excluir").color(Color32::WHITE).strong(),
                    )
                    .fill(COR_PERIGO)
                    .min_size(Vec2::new(105.0, 32.0));

                    let del_resp = ui.add(delete_button);
                    registrar_leitura_ui(
                        ui,
                        &del_resp,
                        format!("Botão confirmar exclusão do perfil {}", profile_name),
                    );
                    if del_resp.clicked() {
                        self.excluir_perfil_atual();
                    }

                    ui.add_space(12.0);

                    let cancel_button = egui::Button::new(
                        RichText::new("Cancelar").color(Color32::WHITE).strong(),
                    )
                    .fill(COR_DESTAQUE_AZUL)
                    .min_size(Vec2::new(105.0, 32.0));

                    let cancel_resp = ui.add(cancel_button);
                    if !del_resp.has_focus() && !cancel_resp.has_focus() {
                        cancel_resp.request_focus();
                        enfileirar_fala_ui(
                            ctx,
                            format!(
                                "Confirmar exclusão do perfil {}. Botão Cancelar focado.",
                                profile_name
                            ),
                        );
                    }
                    registrar_leitura_ui(ui, &cancel_resp, "Botão Cancelar exclusão");
                    if cancel_resp.clicked() {
                        self.confirmando_exclusao_perfil = false;
                    }
                });
            });
    }

    /// Renders a modal confirmation dialog before resetting general preferences
    /// and the active profile's modules to their default values.
    fn render_restore_defaults_popup(
        &mut self,
        ctx: &Context,
        main_window_rect: Option<Rect>,
        screen_center: Pos2,
    ) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.confirmando_restaurar_padroes = false;
            return;
        }

        if let Some(rect) = main_window_rect {
            egui::Area::new(Id::new("backdrop_restaurar_padroes"))
                .order(Order::Middle)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    let (response, painter) = ui.allocate_painter(rect.size(), Sense::click());
                    painter.rect_filled(
                        rect,
                        Rounding::ZERO,
                        Color32::from_black_alpha(150),
                    );
                    if response.clicked() {
                        self.confirmando_restaurar_padroes = false;
                    }
                });
        }

        let profile_name = self
            .perfis
            .get(self.perfil_atual)
            .map(|p| p.nome.clone())
            .unwrap_or_else(|| "Perfil".to_string());

        let popup_frame = Frame::none()
            .fill(COR_FUNDO_SIDEBAR)
            .rounding(Rounding::same(8.0))
            .stroke(Stroke::new(1.5, COR_BRANCO))
            .inner_margin(Margin::same(20.0));

        egui::Window::new("Popup_Restaurar_Padroes")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .movable(false)
            .auto_sized()
            .order(Order::Foreground)
            .pivot(Align2::CENTER_CENTER)
            .fixed_pos(screen_center)
            .frame(popup_frame)
            .show(ctx, |ui| {
                ui.set_max_width(400.0);
                ui.heading(
                    RichText::new("Restaurar Padrões")
                        .color(Color32::WHITE)
                        .strong(),
                );
                ui.add_space(8.0);

                ui.add(
                    egui::Label::new(format!(
                        "Deseja restaurar as preferências gerais e todos os módulos do perfil \"{}\"?",
                        profile_name
                    ))
                    .wrap(),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "Ajustes e a ordem dos cards serão redefinidos.",
                        )
                        .color(COR_TEXTO_SECUNDARIO)
                        .size(12.5),
                    )
                    .wrap(),
                );
                ui.add_space(16.0);

                ui.horizontal(|ui| {
                    let confirm_button = egui::Button::new(
                        RichText::new("Restaurar").color(Color32::WHITE).strong(),
                    )
                    .fill(COR_PERIGO)
                    .min_size(Vec2::new(105.0, 32.0));

                    let confirm_resp = ui.add(confirm_button);
                    registrar_leitura_ui(
                        ui,
                        &confirm_resp,
                        format!(
                            "Botão confirmar restauração de padrões do perfil {}",
                            profile_name
                        ),
                    );
                    if confirm_resp.clicked() {
                        self.executar_restaurar_padroes();
                    }

                    ui.add_space(12.0);

                    let cancel_button = egui::Button::new(
                        RichText::new("Cancelar").color(Color32::WHITE).strong(),
                    )
                    .fill(COR_DESTAQUE_AZUL)
                    .min_size(Vec2::new(105.0, 32.0));

                    let cancel_resp = ui.add(cancel_button);
                    if !confirm_resp.has_focus() && !cancel_resp.has_focus() {
                        cancel_resp.request_focus();
                        enfileirar_fala_ui(
                            ctx,
                            format!(
                                "Confirmar restauração de padrões do perfil {}. Botão Cancelar focado.",
                                profile_name
                            ),
                        );
                    }
                    registrar_leitura_ui(ui, &cancel_resp, "Botão Cancelar restauração");
                    if cancel_resp.clicked() {
                        self.confirmando_restaurar_padroes = false;
                    }
                });
            });
    }
}