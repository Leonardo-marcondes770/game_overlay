//! Global color palette, typography, container frames, and reusable widget helpers
//! for GhostOverlay.

use egui::{Color32, Context, FontId, Frame, Margin, RichText, Rounding, Stroke, TextStyle, Ui, Vec2};

use crate::app::icons::{BancoIcones, Icone};

pub const COR_CIANO: Color32 = Color32::from_rgb(1, 208, 205);
pub const COR_BRANCO: Color32 = Color32::from_rgb(255, 255, 255);
pub const COR_DESTAQUE_AZUL: Color32 = Color32::from_rgb(15, 107, 209);
pub const COR_PERIGO: Color32 = Color32::from_rgb(200, 55, 65);
pub const COR_FUNDO_JANELA: Color32 = Color32::from_rgb(34, 47, 62);
pub const COR_FUNDO_SIDEBAR: Color32 = Color32::from_rgb(11, 18, 26);
pub const COR_FUNDO_CARD: Color32 = Color32::from_rgb(50, 78, 104);
pub const COR_FUNDO_INPUT: Color32 = Color32::from_rgb(24, 34, 46);

/// Returns the outer window frame with a 10px inner margin so edge resize handles
/// remain inside the opaque hit-test region.
pub fn frame_janela() -> Frame {
    Frame::none()
        .fill(COR_FUNDO_JANELA)
        .rounding(8.0)
        .stroke(Stroke::new(1.0, COR_FUNDO_INPUT))
        .inner_margin(Margin::same(10.0))
}

/// Returns the standard card container frame used by accessibility modules.
pub fn frame_card() -> Frame {
    Frame::none()
        .fill(COR_FUNDO_CARD)
        .rounding(6.0)
        .inner_margin(Margin::same(14.0))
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
/// white text across module cards and hover tooltips.
pub fn aplicar_tema_ghost(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = egui::Visuals::dark();

    // Enforce pure white text across all card labels, controls, and hover tooltips.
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
    visuals.selection.stroke = Stroke::new(1.0, COR_BRANCO);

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

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;

        changed |= ui
            .scope(|ui| {
                ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                ui.add_sized(
                    [slider_width, 22.0],
                    egui::Slider::new(valor, range.clone())
                        .show_value(false)
                        .trailing_fill(true),
                )
                .changed()
            })
            .inner;

        changed |= ui
            .add_sized(
                [box_width, 24.0],
                egui::DragValue::new(valor)
                    .range(range)
                    .suffix(sufixo)
                    .max_decimals(decimais)
                    .speed(if decimais == 0 { 0.5 } else { 0.01 }),
            )
            .changed();
    });

    changed
}

/// Renders a module reset icon button with a descriptive hover tooltip.
pub fn botao_reset_card(ui: &mut Ui, icones: &BancoIcones, tooltip: &str) -> bool {
    icones
        .botao_icone(ui, Icone::Reset, 16.0, COR_BRANCO, "Reset", tooltip)
        .clicked()
}

/// Renders a module card header with a bold white title on the left and a reset button on the right.
pub fn cabecalho_card_com_reset(
    ui: &mut Ui,
    icones: &BancoIcones,
    titulo: &str,
    tooltip_reset: &str,
) -> bool {
    let mut was_reset = false;
    ui.horizontal(|ui| {
        ui.heading(RichText::new(titulo).color(COR_BRANCO).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            was_reset = botao_reset_card(ui, icones, tooltip_reset);
        });
    });
    was_reset
}