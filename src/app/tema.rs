use egui::{Color32, Context, FontId, Frame, Margin, Rounding, Stroke, TextStyle, Vec2};

pub const COR_CIANO: Color32 = Color32::from_rgb(1, 208, 205);
pub const COR_DESTAQUE_AZUL: Color32 = Color32::from_rgb(15, 107, 209);
pub const COR_PERIGO: Color32 = Color32::from_rgb(200, 55, 65);
pub const COR_FUNDO_JANELA: Color32 = Color32::from_rgb(34, 47, 62);
pub const COR_FUNDO_SIDEBAR: Color32 = Color32::from_rgb(11, 18, 26);
pub const COR_FUNDO_CARD: Color32 = Color32::from_rgb(50, 78, 104);
pub const COR_FUNDO_INPUT: Color32 = Color32::from_rgb(24, 34, 46);

pub fn frame_janela() -> Frame {
    Frame::none()
        .fill(COR_FUNDO_JANELA)
        .rounding(8.0)
        .stroke(Stroke::new(1.0, COR_FUNDO_INPUT))
        // Margem interna de 10px mantém toda a área de resize dentro do hit-box opaco da janela
        .inner_margin(Margin::same(10.0))
}

pub fn frame_card() -> Frame {
    Frame::none()
        .fill(COR_FUNDO_CARD)
        .rounding(6.0)
        .inner_margin(Margin::same(14.0))
}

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

pub fn aplicar_tema_ghost(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = egui::Visuals::dark();

    visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    // Garante que textos e o ícone de resize no canto inferior direito sejam brancos
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.5, Color32::WHITE);

    // 1. Estado Parado (Inactive)
    visuals.widgets.inactive.bg_fill = COR_FUNDO_JANELA;
    visuals.widgets.inactive.weak_bg_fill = COR_FUNDO_JANELA;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.5, Color32::WHITE);

    // Fundo da caixa numérica ao editar
    visuals.extreme_bg_color = COR_FUNDO_INPUT;

    // 2. Estado Highlight (Hovered)
    visuals.widgets.hovered.bg_fill = COR_DESTAQUE_AZUL;
    visuals.widgets.hovered.weak_bg_fill = COR_DESTAQUE_AZUL;
    visuals.widgets.hovered.fg_stroke = Stroke::new(2.0, Color32::WHITE);

    // 3. Estado Clicando (Active)
    visuals.widgets.active.bg_fill = COR_DESTAQUE_AZUL;
    visuals.widgets.active.weak_bg_fill = COR_DESTAQUE_AZUL;
    visuals.widgets.active.fg_stroke = Stroke::new(2.0, Color32::WHITE);

    visuals.window_fill = COR_FUNDO_JANELA;
    visuals.window_stroke = Stroke::new(1.0, COR_FUNDO_INPUT);

    // Seleção e destaque de texto editável
    visuals.selection.bg_fill = COR_DESTAQUE_AZUL;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.override_text_color = None;

    let raio_borda = 4.0;
    visuals.window_rounding = Rounding::same(8.0);
    visuals.widgets.noninteractive.rounding = Rounding::same(raio_borda);
    visuals.widgets.inactive.rounding = Rounding::same(raio_borda);
    visuals.widgets.hovered.rounding = Rounding::same(raio_borda);
    visuals.widgets.active.rounding = Rounding::same(raio_borda);

    // Zona de agarre para redimensionar as bordas e cantos da janela
    style.interaction.resize_grab_radius_side = 8.0;
    style.interaction.resize_grab_radius_corner = 18.0;

    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.slider_width = 140.0;
    style.spacing.interact_size.y = 22.0;
    style.spacing.button_padding = Vec2::new(14.0, 7.0);

    // Scrollbar com canal próprio (não sobrepõe os cards da direita)
    style.spacing.scroll.floating = false;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.bar_inner_margin = 6.0;
    style.spacing.scroll.bar_outer_margin = 4.0;

    style.text_styles = [
        (TextStyle::Heading, FontId::proportional(16.5)),
        (TextStyle::Body, FontId::proportional(13.5)),
        (TextStyle::Button, FontId::proportional(13.5)),
    ]
    .into();

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn slider_com_caixa(
    ui: &mut egui::Ui,
    valor: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    sufixo: &str,
    decimais: usize,
) -> bool {
    let mut mudou = false;
    let largura_caixa = 74.0;
    let espaco = 8.0;
    let largura_barra = (ui.available_width() - largura_caixa - espaco).max(40.0);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = espaco;

        mudou |= ui
            .scope(|ui| {
                ui.visuals_mut().selection.bg_fill = Color32::WHITE;
                ui.add_sized(
                    [largura_barra, 22.0],
                    egui::Slider::new(valor, range.clone())
                        .show_value(false)
                        .trailing_fill(true),
                )
                .changed()
            })
            .inner;

        mudou |= ui
            .add_sized(
                [largura_caixa, 24.0],
                egui::DragValue::new(valor)
                    .range(range)
                    .suffix(sufixo)
                    .max_decimals(decimais)
                    .speed(if decimais == 0 { 0.5 } else { 0.01 }),
            )
            .changed();
    });

    mudou
}

pub fn botao_reset_card(ui: &mut egui::Ui, tooltip: &str) -> bool {
    ui.add(
        egui::Button::new(egui::RichText::new("↺").size(14.0))
            .min_size(Vec2::new(26.0, 24.0)),
    )
    .on_hover_text(tooltip)
    .clicked()
}

pub fn cabecalho_card_com_reset(ui: &mut egui::Ui, titulo: &str, tooltip: &str) -> bool {
    let mut resetou = false;
    ui.horizontal(|ui| {
        ui.heading(egui::RichText::new(titulo).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            resetou = botao_reset_card(ui, tooltip);
        });
    });
    resetou
}

pub fn desenhar_icone_resize(ui: &egui::Ui, rect: egui::Rect) {
    let painter = ui.painter();
    let cor = Color32::WHITE;
    let stroke = Stroke::new(1.5, cor);
    let canto = rect.max - Vec2::splat(3.0);

    for offset in [4.0, 8.0, 12.0] {
        painter.line_segment(
            [
                egui::pos2(canto.x - offset, canto.y),
                egui::pos2(canto.x, canto.y - offset),
            ],
            stroke,
        );
    }
}