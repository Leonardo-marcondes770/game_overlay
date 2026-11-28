//! Embedded UI icon texture bank with Lanczos3 supersampling and tinted widget helpers.

use std::collections::HashMap;

use egui::{Color32, Context, Image, Response, TextureHandle, TextureOptions, Ui, Vec2, WidgetText};
use image::imageops::FilterType;

/// Target pixel dimension (`2x` supersampled for `14px–16px` UI icons) used when
/// downscaling high-resolution source PNGs with Lanczos3 filtering.
const ICON_SUPERSAMPLE_PX: u32 = 32;

/// Identifiers for all embedded UI action and navigation icons.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icone {
    Renomear,
    Salvar,
    EditarCards,
    Remover,
    Minimizar,
    Fechar,
    Guia,
    Config,
    Reset,
    SetaCima,
    SetaBaixo,
}

impl Icone {
    /// Returns the static manifest mapping each icon variant to its texture ID
    /// and embedded PNG asset bytes.
    fn all_assets() -> &'static [(Icone, &'static str, &'static [u8])] {
        &[
            (
                Icone::Renomear,
                "icone_renomear",
                include_bytes!("../../assets/icons/renomear.png"),
            ),
            (
                Icone::Salvar,
                "icone_salvar",
                include_bytes!("../../assets/icons/salvar.png"),
            ),
            (
                Icone::EditarCards,
                "icone_editar_cards",
                include_bytes!("../../assets/icons/editar_cards.png"),
            ),
            (
                Icone::Remover,
                "icone_remover",
                include_bytes!("../../assets/icons/excluir.png"),
            ),
            (
                Icone::Minimizar,
                "icone_minimizar",
                include_bytes!("../../assets/icons/minimize.png"),
            ),
            (
                Icone::Fechar,
                "icone_fechar",
                include_bytes!("../../assets/icons/fechar.png"),
            ),
            (
                Icone::Guia,
                "icone_guia",
                include_bytes!("../../assets/icons/guia.png"),
            ),
            (
                Icone::Config,
                "icone_config",
                include_bytes!("../../assets/icons/config.png"),
            ),
            (
                Icone::Reset,
                "icone_resetar",
                include_bytes!("../../assets/icons/reset.png"),
            ),
            (
                Icone::SetaCima,
                "icone_seta_cima",
                include_bytes!("../../assets/icons/seta_cima.png"),
            ),
            (
                Icone::SetaBaixo,
                "icone_seta_baixo",
                include_bytes!("../../assets/icons/seta_baixo.png"),
            ),
        ]
    }
}

/// GPU texture cache for UI icons preprocessed with high-precision Lanczos3 resampling.
pub struct BancoIcones {
    textures: HashMap<Icone, TextureHandle>,
}

impl BancoIcones {
    /// Decodes all embedded icon assets, applies Lanczos3 downscaling when larger
    /// than `ICON_SUPERSAMPLE_PX` to avoid bilinear aliasing, and uploads them without
    /// trilinear mipmap blur.
    pub fn carregar(ctx: &Context) -> Self {
        let mut textures = HashMap::new();

        for &(icon, texture_name, bytes) in Icone::all_assets() {
            if let Ok(decoded) = image::load_from_memory(bytes) {
                let processed =
                    if decoded.width() > ICON_SUPERSAMPLE_PX || decoded.height() > ICON_SUPERSAMPLE_PX
                    {
                        decoded.resize(
                            ICON_SUPERSAMPLE_PX,
                            ICON_SUPERSAMPLE_PX,
                            FilterType::Lanczos3,
                        )
                    } else {
                        decoded
                    };

                let rgba = processed.to_rgba8();
                let dimensions = [rgba.width() as usize, rgba.height() as usize];
                let color_image =
                    egui::ColorImage::from_rgba_unmultiplied(dimensions, rgba.as_raw());
                let handle =
                    ctx.load_texture(texture_name, color_image, TextureOptions::LINEAR);
                textures.insert(icon, handle);
            }
        }

        Self { textures }
    }

    /// Creates a sized and color-tinted `egui::Image` widget for the requested icon.
    pub fn imagem(&self, icone: Icone, tamanho: f32, tint: Color32) -> Option<Image<'_>> {
        self.texturas().get(&icone).map(|tex| {
            Image::new(tex)
                .fit_to_exact_size(Vec2::splat(tamanho))
                .tint(tint)
        })
    }

    #[inline]
    fn texturas(&self) -> &HashMap<Icone, TextureHandle> {
        &self.textures
    }

    /// Renders a square icon-only button with a text fallback and hover tooltip.
    pub fn botao_icone(
        &self,
        ui: &mut Ui,
        icone: Icone,
        tamanho: f32,
        tint: Color32,
        fallback: &str,
        tooltip: &str,
    ) -> Response {
        let response = if let Some(img) = self.imagem(icone, tamanho, tint) {
            ui.add(egui::Button::image(img).min_size(Vec2::splat(tamanho + 10.0)))
        } else {
            ui.small_button(fallback)
        };
        response.on_hover_text(tooltip)
    }

    /// Renders a button combining a leading tinted icon and a text label.
    pub fn botao_icone_texto(
        &self,
        ui: &mut Ui,
        icone: Icone,
        tamanho: f32,
        tint: Color32,
        texto: impl Into<WidgetText>,
    ) -> Response {
        if let Some(img) = self.imagem(icone, tamanho, tint) {
            ui.add(egui::Button::image_and_text(img, texto))
        } else {
            ui.button(texto)
        }
    }
}