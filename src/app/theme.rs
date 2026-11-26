//! Global color palette, typography, container frames, keyboard focus helpers,
//! overlay UI screen-reader hooks, and reusable widget helpers for GhostOverlay.

use egui::{
    Align, CollapsingResponse, Color32, Context, EventFilter, FontId, Frame, Id, Key, Margin,
    Response, RichText, Rounding, Sense, Shape, Stroke, TextStyle, Ui, Vec2, WidgetText,
};

use crate::app::icons::{BancoIcones, Icone};

pub const COR_CIANO: Color32 = Color32::from_rgb(1, 208, 205);
pub const COR_BRANCO: Color32 = Color32::from_rgb(255, 255, 255);
pub const COR_DESTAQUE_AZUL: Color32 = Color32::from_rgb(15, 107, 209);
pub const COR_PERIGO: Color32 = Color32::from_rgb(200, 55, 65);
pub const COR_FUNDO_JANELA: Color32 = Color32::from_rgb(34, 47, 62);
pub const COR_FUNDO_SIDEBAR: Color32 = Color32::from_rgb(11, 18, 26);
pub const COR_FUNDO_CARD: Color32 = Color32::from_rgb(50, 78, 104);
pub const COR_FUNDO_INPUT: Color32 = Color32::from_rgb(24, 34, 46);

const ID_MASTER_ATIVO: &str = "ghost_overlay_master_ativo";
const ID_CARD_GREYED: &str = "ghost_overlay_card_greyed";
const ID_LEITOR_UI_ATIVO: &str = "ghost_overlay_leitor_ui_ativo";
const ID_LEITOR_UI_ULTIMO_ID: &str = "ghost_overlay_leitor_ui_ultimo_id";
const ID_LEITOR_UI_FILA_FALA: &str = "ghost_overlay_leitor_ui_fila_fala";
const ID_ULTIMO_INTERAGIDO: &str = "ghost_overlay_ultimo_interagido";

/// Stores whether the master overlay switch is active for downstream widget styling.
pub fn definir_estado_master_ui(ctx: &Context, overlay_ativo: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::new(ID_MASTER_ATIVO), overlay_ativo));
}

/// Updates whether the built-in overlay UI reader is active.
pub fn definir_estado_leitor_ui(ctx: &Context, leitor_ui_ativo: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::new(ID_LEITOR_UI_ATIVO), leitor_ui_ativo));
}

/// Clears the remembered last-interacted widget so initial focus is reassigned cleanly
/// when the overlay menu is reopened.
pub fn limpar_ultimo_interagido(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp::<Option<Id>>(Id::new(ID_ULTIMO_INTERAGIDO), None));
}

/// Immediately queues a spoken announcement for the overlay UI reader when enabled.
pub fn enfileirar_fala_ui(ctx: &Context, texto: impl Into<String>) {
    let texto = texto.into();
    if texto.trim().is_empty() {
        return;
    }
    ctx.data_mut(|d| {
        d.insert_temp(Id::new(ID_LEITOR_UI_FILA_FALA), Some(texto));
    });
}

/// Consumes any pending UI screen-reader speech request produced during the current frame.
pub fn consumir_fala_ui(ctx: &Context) -> Option<String> {
    ctx.data_mut(|d| {
        d.get_temp::<Option<String>>(Id::new(ID_LEITOR_UI_FILA_FALA))
            .flatten()
            .inspect(|_| {
                d.insert_temp::<Option<String>>(Id::new(ID_LEITOR_UI_FILA_FALA), None);
            })
    })
}

fn master_esta_ativo(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::new(ID_MASTER_ATIVO)).unwrap_or(true))
}

fn leitor_ui_esta_ativo(ctx: &Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(Id::new(ID_LEITOR_UI_ATIVO))
            .unwrap_or(false)
    })
}

/// Returns a widget `Sense` that supports both pointer clicks and keyboard focus (`Tab`/arrows).
pub fn sense_focavel() -> Sense {
    Sense::click().union(Sense::focusable_noninteractive())
}

/// Draws a high-contrast keyboard focus outline around a widget, keeps it visible
/// inside any enclosing `ScrollArea` when focused via Tab/arrows, and announces its
/// description when the overlay UI screen reader is enabled.
pub fn registrar_leitura_ui(ui: &Ui, response: &Response, descricao: impl Into<String>) {
    let any_arrow_pressed = ui.ctx().input(|i| {
        i.key_pressed(Key::ArrowUp)
            || i.key_pressed(Key::ArrowDown)
            || i.key_pressed(Key::ArrowLeft)
            || i.key_pressed(Key::ArrowRight)
    });

    if response.clicked() || response.has_focus() {
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new(ID_ULTIMO_INTERAGIDO), Some(response.id)));
    }

    if any_arrow_pressed && ui.ctx().memory(|m| m.focused()).is_none() {
        let last_interacted = ui
            .ctx()
            .data(|d| d.get_temp::<Option<Id>>(Id::new(ID_ULTIMO_INTERAGIDO)).flatten());
        if last_interacted == Some(response.id) {
            response.request_focus();
            response.scroll_to_me(Some(Align::Center));
            ui.ctx().request_repaint();
        }
    }

    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            Rounding::same(5.0),
            Stroke::new(2.0, COR_CIANO),
        );
    }

    if response.gained_focus() || (response.has_focus() && response.changed()) {
        response.scroll_to_me(Some(Align::Center));
        ui.ctx().request_repaint();
    }

    if !leitor_ui_esta_ativo(ui.ctx()) {
        return;
    }

    let pointer_moved = ui.ctx().input(|i| i.pointer.delta().length_sq() > 0.5);
    let last_spoken_id = ui
        .ctx()
        .data(|d| d.get_temp::<Option<Id>>(Id::new(ID_LEITOR_UI_ULTIMO_ID)).flatten());

    let should_speak = response.gained_focus()
        || (response.has_focus() && response.changed())
        || (response.hovered() && pointer_moved && last_spoken_id != Some(response.id));

    if should_speak {
        let texto = descricao.into();
        ui.ctx().data_mut(|d| {
            d.insert_temp(Id::new(ID_LEITOR_UI_ULTIMO_ID), Some(response.id));
            d.insert_temp(Id::new(ID_LEITOR_UI_FILA_FALA), Some(texto));
        });
    }
}

/// Renders a control label and records it so the immediately following slider/input
/// can announce its name to the overlay UI reader.
pub fn rotulo_controle(ui: &mut Ui, texto: &str) -> Response {
    ui.data_mut(|d| d.insert_temp(ui.id().with("ultimo_rotulo"), texto.to_string()));
    ui.label(texto)
}

/// Renders a readable text block that can be focused with Tab and arrow keys,
/// outlined in cyan, scrolled into view, and spoken by the overlay UI reader.
pub fn texto_acessivel(ui: &mut Ui, texto: &str) -> Response {
    let response = ui.add(egui::Label::new(texto).wrap().sense(sense_focavel()));
    registrar_leitura_ui(ui, &response, texto);
    response
}

/// Renders a checkbox with keyboard focus outline and overlay UI screen-reader support.
pub fn checkbox_acessivel(ui: &mut Ui, checked: &mut bool, texto: &str) -> Response {
    let response = ui.checkbox(checked, texto);
    let estado = if *checked { "marcado" } else { "desmarcado" };
    registrar_leitura_ui(
        ui,
        &response,
        format!("Caixa de seleção {}, {}", texto, estado),
    );
    response
}

/// Renders a button with keyboard focus outline and overlay UI screen-reader support.
pub fn botao_acessivel(ui: &mut Ui, texto: &str) -> Response {
    let response = ui.button(texto);
    registrar_leitura_ui(ui, &response, format!("Botão {}", texto));
    response
}

/// Renders a dropdown option with keyboard focus outline and overlay UI screen-reader support.
pub fn opcao_selecionavel_acessivel<Value: PartialEq>(
    ui: &mut Ui,
    current_value: &mut Value,
    selected_value: Value,
    texto: &str,
) -> Response {
    let is_selected = *current_value == selected_value;
    let response = ui.selectable_value(current_value, selected_value, texto);
    if is_selected && ui.ctx().memory(|m| m.focused()).is_none() {
        response.request_focus();
    }
    let estado = if is_selected {
        "selecionado"
    } else {
        "opção"
    };
    registrar_leitura_ui(ui, &response, format!("{}, {}", texto, estado));
    response
}

/// Renders a styled dropdown option (`RichText` / `WidgetText`) while announcing plain text.
pub fn opcao_selecionavel_rich_acessivel<Value: PartialEq>(
    ui: &mut Ui,
    current_value: &mut Value,
    selected_value: Value,
    label: impl Into<WidgetText>,
    texto_leitura: &str,
) -> Response {
    let is_selected = *current_value == selected_value;
    let response = ui.selectable_value(current_value, selected_value, label);
    if is_selected && ui.ctx().memory(|m| m.focused()).is_none() {
        response.request_focus();
    }
    let estado = if is_selected {
        "selecionado"
    } else {
        "opção"
    };
    registrar_leitura_ui(ui, &response, format!("{}, {}", texto_leitura, estado));
    response
}

/// Renders a collapsible advanced options section with a visible keyboard focus ring,
/// automatic scroll-into-view, and spoken state announcements.
pub fn secao_avancada_acessivel<R>(
    ui: &mut Ui,
    id_salt: &str,
    titulo: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> CollapsingResponse<R> {
    let collapsing = egui::CollapsingHeader::new(titulo)
        .id_salt(id_salt)
        .default_open(false)
        .show(ui, add_contents);

    let is_open = collapsing.openness > 0.5;
    let estado = if is_open {
        "expandida"
    } else {
        "recolhida, pressione Enter para expandir"
    };
    registrar_leitura_ui(
        ui,
        &collapsing.header_response,
        format!("Seção {}, {}", titulo, estado),
    );

    collapsing
}

/// Returns the outer window frame with zero inner margin so the left navigation
/// sidebar sits flush against the window edges.
pub fn frame_janela() -> Frame {
    Frame::none()
        .fill(COR_FUNDO_JANELA)
        .rounding(8.0)
        .stroke(Stroke::new(1.0, COR_FUNDO_INPUT))
        .inner_margin(Margin::ZERO)
}

/// Returns the standard card container frame used by accessibility modules.
pub fn frame_card() -> Frame {
    Frame::none()
        .fill(COR_FUNDO_CARD)
        .rounding(6.0)
        .inner_margin(Margin::same(14.0))
}

/// Returns a card frame styled normally when the overlay is active, or greyed out
/// (using only existing palette colors) when the master toggle is turned off.
pub fn frame_card_estado(overlay_ativo: bool, modulo_ativo: bool) -> Frame {
    if !overlay_ativo && modulo_ativo {
        Frame::none()
            .fill(COR_FUNDO_JANELA)
            .stroke(Stroke::new(1.0, Color32::from_gray(120)))
            .rounding(6.0)
            .inner_margin(Margin::same(14.0))
    } else {
        frame_card()
    }
}

/// Executes `add_contents` with muted existing palette colors when an enabled module
/// is paused by the master toggle, keeping all controls interactive.
pub fn escopo_card_greyed<R>(
    ui: &mut Ui,
    greyed_out: bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new(ID_CARD_GREYED), greyed_out));

    let result = if greyed_out {
        ui.scope(|ui| {
            let muted = Color32::from_gray(120);
            let visuals = ui.visuals_mut();
            visuals.override_text_color = Some(muted);
            visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, muted);
            visuals.widgets.inactive.fg_stroke = Stroke::new(1.5, muted);
            visuals.widgets.inactive.bg_fill = COR_FUNDO_INPUT;
            visuals.widgets.inactive.weak_bg_fill = COR_FUNDO_INPUT;
            visuals.selection.bg_fill = muted;
            add_contents(ui)
        })
        .inner
    } else {
        add_contents(ui)
    };

    ui.ctx()
        .data_mut(|d| d.insert_temp(Id::new(ID_CARD_GREYED), false));

    result
}

/// Registers the primary proportional font family (`Verdana`) when available on Windows.
pub fn configurar_fontes(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();

    if let Ok(font_bytes) = std::fs::read("C:\\Windows\\Fonts\\verdana.ttf") {
        fonts.font_data.insert(
            "verdana".to_owned(),
            egui::FontData::from_owned(font_bytes),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "verdana".to_owned());
    }

    ctx.set_fonts(fonts);
}

/// Configures the global `egui` theme visuals, spacing, typography, and high-contrast
/// white text across module cards, keyboard focus indicators, and hover tooltips.
pub fn aplicar_tema_ghost(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = egui::Visuals::dark();

    visuals.override_text_color = Some(COR_BRANCO);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, COR_BRANCO);
    visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;

    visuals.widgets.inactive.bg_fill = COR_FUNDO_JANELA;
    visuals.widgets.inactive.weak_bg_fill = COR_FUNDO_JANELA;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.5, COR_BRANCO);

    visuals.extreme_bg_color = COR_FUNDO_INPUT;

    visuals.widgets.hovered.bg_fill = COR_DESTAQUE_AZUL;
    visuals.widgets.hovered.weak_bg_fill = COR_DESTAQUE_AZUL;
    visuals.widgets.hovered.fg_stroke = Stroke::new(2.0, COR_BRANCO);

    visuals.widgets.active.bg_fill = COR_DESTAQUE_AZUL;
    visuals.widgets.active.weak_bg_fill = COR_DESTAQUE_AZUL;
    visuals.widgets.active.fg_stroke = Stroke::new(2.0, COR_BRANCO);

    visuals.window_fill = COR_FUNDO_JANELA;
    visuals.window_stroke = Stroke::new(1.0, COR_FUNDO_INPUT);

    visuals.selection.bg_fill = COR_DESTAQUE_AZUL;
    visuals.selection.stroke = Stroke::new(2.0, COR_CIANO);

    let corner_radius = 4.0;
    visuals.window_rounding = Rounding::same(8.0);
    visuals.widgets.noninteractive.rounding = Rounding::same(corner_radius);
    visuals.widgets.inactive.rounding = Rounding::same(corner_radius);
    visuals.widgets.hovered.rounding = Rounding::same(corner_radius);
    visuals.widgets.active.rounding = Rounding::same(corner_radius);

    style.interaction.resize_grab_radius_side = 8.0;
    style.interaction.resize_grab_radius_corner = 18.0;

    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.slider_width = 160.0;
    style.spacing.interact_size.y = 22.0;
    style.spacing.button_padding = Vec2::new(14.0, 7.0);

    style.spacing.scroll.floating = false;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.bar_inner_margin = 6.0;
    style.spacing.scroll.bar_outer_margin = 4.0;

    style.text_styles = [
        (TextStyle::Small, FontId::proportional(12.0)),
        (TextStyle::Body, FontId::proportional(14.0)),
        (TextStyle::Button, FontId::proportional(14.0)),
        (TextStyle::Heading, FontId::proportional(17.0)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]
    .into();

    style.visuals = visuals;
    ctx.set_style(style);
}

/// Renders an animated pill-shaped ON/OFF toggle switch.
pub fn toggle_switch(ui: &mut Ui, active: &mut bool) -> Response {
    toggle_switch_interno(ui, active, true)
}

fn toggle_switch_interno(ui: &mut Ui, active: &mut bool, respect_master_pause: bool) -> Response {
    let desired_size = Vec2::new(38.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());

    if response.clicked() {
        *active = !*active;
        response.mark_changed();
    }

    let greyed_out = respect_master_pause && !master_esta_ativo(ui.ctx());
    let muted = Color32::from_gray(120);

    let anim_t = ui.ctx().animate_bool(response.id, *active);
    let radius = rect.height() * 0.5;
    let track_color = if *active {
        if greyed_out {
            muted
        } else {
            COR_CIANO
        }
    } else {
        COR_FUNDO_INPUT
    };
    let border_color = if response.hovered() || response.has_focus() {
        COR_BRANCO
    } else if *active && !greyed_out {
        COR_CIANO
    } else {
        muted
    };
    let thumb_color = if !*active && greyed_out {
        muted
    } else {
        COR_BRANCO
    };

    ui.painter()
        .rect_filled(rect, Rounding::same(radius), track_color);
    ui.painter()
        .rect_stroke(rect, Rounding::same(radius), Stroke::new(1.0, border_color));

    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.5),
            Rounding::same(radius + 2.5),
            Stroke::new(2.0, COR_CIANO),
        );
    }

    let thumb_radius = radius - 3.0;
    let thumb_x = egui::lerp((rect.min.x + radius)..=(rect.max.x - radius), anim_t);
    let thumb_center = egui::pos2(thumb_x, rect.center().y);

    ui.painter()
        .circle_filled(thumb_center, thumb_radius, thumb_color);

    response
}

/// Renders the header master toggle switch (always displays its own active cyan state).
pub fn toggle_switch_master(ui: &mut Ui, active: &mut bool) -> Response {
    toggle_switch_interno(ui, active, false)
}

/// Renders a horizontal slider paired with a precision numeric `DragValue` input box.
pub fn slider_com_caixa(
    ui: &mut Ui,
    valor: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    sufixo: &str,
    decimais: usize,
) -> bool {
    let mut changed = false;
    let box_width = 74.0;
    let gap = 8.0;
    let slider_width = (ui.available_width() - box_width - gap).max(40.0);
    let greyed_out = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(Id::new(ID_CARD_GREYED)).unwrap_or(false));
    let fill_color = if greyed_out {
        Color32::from_gray(120)
    } else {
        COR_BRANCO
    };

    let rotulo = ui
        .data_mut(|d| d.remove_temp::<String>(ui.id().with("ultimo_rotulo")))
        .unwrap_or_else(|| "Valor".to_string());

    let step = match decimais {
        0 => 1.0,
        1 => 0.1,
        _ => 0.05,
    };

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        let slider_resp = ui
            .scope(|ui| {
                ui.visuals_mut().selection.bg_fill = fill_color;
                ui.add_sized(
                    [slider_width, 22.0],
                    egui::Slider::new(valor, range.clone())
                        .show_value(false)
                        .trailing_fill(true),
                )
            })
            .inner;

        if slider_resp.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    slider_resp.id,
                    EventFilter {
                        horizontal_arrows: true,
                        ..Default::default()
                    },
                );
            });
        }

        changed |= slider_resp.changed();

        let valor_fmt = format!("{:.*}", decimais, *valor);
        registrar_leitura_ui(
            ui,
            &slider_resp,
            format!("{}, controle deslizante, {}{}", rotulo, valor_fmt, sufixo),
        );

        let mut box_resp = ui.add_sized(
            [box_width, 24.0],
            egui::DragValue::new(valor)
                .range(range.clone())
                .suffix(sufixo)
                .max_decimals(decimais)
                .speed(if decimais == 0 { 0.5 } else { 0.01 }),
        );

        if box_resp.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    box_resp.id,
                    EventFilter {
                        vertical_arrows: true,
                        ..Default::default()
                    },
                );
            });

            let up = ui.input(|i| i.key_pressed(Key::ArrowUp));
            let down = ui.input(|i| i.key_pressed(Key::ArrowDown));
            if up || down {
                let delta = if up { step } else { -step };
                *valor = (*valor + delta).clamp(*range.start(), *range.end());
                box_resp.mark_changed();
            }
        }

        changed |= box_resp.changed();

        let valor_fmt_box = format!("{:.*}", decimais, *valor);
        registrar_leitura_ui(
            ui,
            &box_resp,
            format!("{}, campo numérico, {}{}", rotulo, valor_fmt_box, sufixo),
        );
    });

    changed
}

/// Renders a module reset icon button with a descriptive hover tooltip and keyboard focus support.
pub fn botao_reset_card(ui: &mut Ui, icones: &BancoIcones, tooltip: &str) -> bool {
    let greyed_out = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(Id::new(ID_CARD_GREYED)).unwrap_or(false));
    let tint = if greyed_out {
        Color32::from_gray(120)
    } else {
        COR_BRANCO
    };
    let resp = icones.botao_icone(ui, Icone::Reset, 16.0, tint, "Reset", tooltip);
    registrar_leitura_ui(ui, &resp, format!("Botão {}", tooltip));
    resp.clicked()
}

/// Renders a collapsible module card header with a vector chevron and bold title
/// on the left, and a dedicated ON/OFF toggle switch alongside a reset button on the right.
/// Returns `(toggled, reset_clicked, is_expanded)`.
pub fn cabecalho_card_com_toggle(
    ui: &mut Ui,
    icones: &BancoIcones,
    titulo: &str,
    ativo: &mut bool,
    tooltip_reset: &str,
) -> (bool, bool, bool) {
    let mut toggled = false;
    let mut was_reset = false;

    let collapse_id = ui.make_persistent_id(("card_expanded", titulo));
    let mut is_expanded = ui.data_mut(|d| d.get_temp::<bool>(collapse_id).unwrap_or(true));

    let is_greyed_out = !master_esta_ativo(ui.ctx()) && *ativo;
    let header_color = if is_greyed_out {
        Color32::from_gray(120)
    } else {
        COR_BRANCO
    };

    ui.horizontal(|ui| {
        let header_resp = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (icon_rect, _) =
                    ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                let center = icon_rect.center();
                let points = if is_expanded {
                    vec![
                        egui::pos2(center.x - 4.5, center.y - 2.5),
                        egui::pos2(center.x + 4.5, center.y - 2.5),
                        egui::pos2(center.x, center.y + 3.5),
                    ]
                } else {
                    vec![
                        egui::pos2(center.x - 2.5, center.y - 4.5),
                        egui::pos2(center.x + 3.5, center.y),
                        egui::pos2(center.x - 2.5, center.y + 4.5),
                    ]
                };
                ui.painter()
                    .add(Shape::convex_polygon(points, header_color, Stroke::NONE));

                ui.add(
                    egui::Label::new(
                        RichText::new(titulo)
                            .size(17.0)
                            .color(header_color)
                            .strong(),
                    )
                    .sense(sense_focavel()),
                )
            })
            .inner;

        let collapse_tip = if is_expanded {
            "Recolher card"
        } else {
            "Expandir card"
        };
        let header_resp = header_resp.on_hover_text(collapse_tip);
        if header_resp.clicked() {
            is_expanded = !is_expanded;
            ui.data_mut(|d| d.insert_temp(collapse_id, is_expanded));
        }

        let expand_state = if is_expanded {
            "expandida"
        } else {
            "recolhida"
        };
        registrar_leitura_ui(
            ui,
            &header_resp,
            format!("Seção {}, {}", titulo, expand_state),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            was_reset = botao_reset_card(ui, icones, tooltip_reset);
            ui.add_space(4.0);
            let toggle_tip = if *ativo {
                "Desligar recurso"
            } else {
                "Ligar recurso"
            };
            let toggle_resp = toggle_switch(ui, ativo).on_hover_text(toggle_tip);
            toggled = toggle_resp.changed();
            let toggle_state = if *ativo { "ligado" } else { "desligado" };
            registrar_leitura_ui(
                ui,
                &toggle_resp,
                format!("Interruptor {}, {}", titulo, toggle_state),
            );
        });
    });

    (toggled, was_reset, is_expanded)
}