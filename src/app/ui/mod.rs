mod cards_content;
mod cards_grid;
mod navigation;

use egui::{
    Align2, Color32, Context, CursorIcon, Frame, Id, Key, Margin, Order, Pos2, Rect, RichText,
    Rounding, Sense, Stroke, Vec2,
};

use crate::app::theme::{
    enfileirar_fala_ui, frame_janela, registrar_leitura_ui, COR_BRANCO, COR_CIANO,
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
    /// Renders the draggable, keyboard-accessible circular launcher button when minimized.
    pub(in crate::app) fn render_floating_logo(&mut self, ctx: &Context) {
        let monitor = primary_monitor_rect(ctx);
        let diameter = 54.0;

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

                let border_color = if response.has_focus() {
                    COR_CIANO
                } else if response.hovered() || response.dragged() {
                    COR_DESTAQUE_AZUL
                } else {
                    COR_BRANCO
                };

                let center = rect.center();
                let radius = diameter * 0.5 - 1.0;

                ui.painter().circle_filled(center, radius, COR_FUNDO_SIDEBAR);
                ui.painter()
                    .circle_stroke(center, radius, Stroke::new(2.0, border_color));

                if let Some(texture) = &self.logo_texture {
                    let image_rect = Rect::from_center_size(center, Vec2::splat(34.0));
                    egui::Image::new(texture).paint_at(ui, image_rect);
                } else {
                    ui.painter().text(
                        center,
                        Align2::CENTER_CENTER,
                        "GO",
                        egui::FontId::proportional(18.0),
                        COR_BRANCO,
                    );
                }

                if response.clicked() {
                    self.modo_menu_interativo = true;
                }

                if response.secondary_clicked() {
                    self.config.mostrar_logo_flutuante = false;
                    self.config.marcar_sujo();
                }

                let response = response.on_hover_text(
                    "GhostOverlay\n- Clique esquerdo ou Enter: Abrir menu\n- Arraste ou setas: Mover logo\n- Clique direito: Esconder logo",
                );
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

    /// Renders the main frameless overlay window containing the left navigation sidebar
    /// and the right module content area.
    pub(in crate::app) fn render_main_window(&mut self, ctx: &Context) {
        let monitor = primary_monitor_rect(ctx);
        let initial_width = (monitor.width() * 0.80).clamp(1040.0, 1280.0);
        let initial_height = (monitor.height() * 0.80).clamp(640.0, 780.0);
        let initial_pos = egui::pos2(
            monitor.center().x - initial_width * 0.5,
            monitor.center().y - initial_height * 0.5,
        );

        let window_response = egui::Window::new("GhostOverlay_Principal")
            .title_bar(false)
            .resizable(true)
            .collapsible(false)
            .movable(true)
            .frame(frame_janela())
            .default_pos(initial_pos)
            .default_size(Vec2::new(initial_width, initial_height))
            .min_size(Vec2::new(640.0, 460.0))
            .show(ctx, |ui| {
                let total_rect = ui.available_rect_before_wrap();
                ui.expand_to_include_rect(total_rect);

                let sidebar_width = 185.0;
                let sidebar_rect = Rect::from_min_size(
                    total_rect.min,
                    egui::vec2(sidebar_width, total_rect.height()),
                );
                let content_rect = Rect::from_min_max(
                    egui::pos2(total_rect.min.x + sidebar_width, total_rect.min.y),
                    total_rect.max,
                );

                self.render_sidebar(ui, sidebar_rect);
                self.render_content_area(ui, ctx, content_rect);
            });

        let main_window_rect = window_response.as_ref().map(|r| r.response.rect);

        if !self.confirmando_exclusao_perfil && self.card_arrastando.is_none() {
            if let Some(win_rect) = main_window_rect {
                self.update_window_resize_cursor(ctx, win_rect);
            }
        }

        if self.confirmando_exclusao_perfil {
            self.render_delete_profile_popup(ctx, main_window_rect, monitor.center());
        }
    }

    /// Updates the pointer icon when hovering near window edges or corners
    /// to provide clear resize affordances on the frameless overlay window.
    fn update_window_resize_cursor(&self, ctx: &Context, win_rect: Rect) {
        let Some(pointer_pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };

        let over_top_controls =
            pointer_pos.y <= win_rect.min.y + 42.0 && pointer_pos.x >= win_rect.max.x - 160.0;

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
                        Rounding::same(8.0),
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
            .rounding(8.0)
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
}