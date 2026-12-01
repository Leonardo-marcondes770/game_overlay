//! Motion-sickness reduction overlays (peripheral vignette and static screen anchors).

use egui::{Color32, Context, Order, Rect, Stroke, Ui};
use serde::{Deserialize, Serialize};

use crate::app::icons::BancoIcones;
use crate::app::theme::{
    cabecalho_card_com_toggle, checkbox_acessivel, opcao_selecionavel_acessivel,
    registrar_leitura_ui, rotulo_controle, secao_avancada_acessivel, slider_com_caixa, COR_BRANCO,
};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TipoAncora {
    Nenhuma,
    PontosLaterais,
    CantosCabine,
    LinhaHorizonte,
}

impl TipoAncora {
    pub fn nome(&self) -> &'static str {
        match self {
            Self::Nenhuma => "Nenhuma",
            Self::PontosLaterais => "Pontos Laterais",
            Self::CantosCabine => "Cantos da Tela",
            Self::LinhaHorizonte => "Linha do Horizonte",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GerenciadorConforto {
    pub ativo: bool,
    pub vinheta_ativa: bool,
    pub abertura_vinheta: f32,
    pub opacidade_vinheta: f32,
    pub tipo_ancora: TipoAncora,
    pub opacidade_ancora: f32,
}

impl Default for GerenciadorConforto {
    fn default() -> Self {
        Self {
            ativo: false,
            vinheta_ativa: true,
            abertura_vinheta: 0.72,
            opacidade_vinheta: 0.55,
            tipo_ancora: TipoAncora::PontosLaterais,
            opacidade_ancora: 0.65,
        }
    }
}

fn primary_monitor_rect(ctx: &Context) -> Rect {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    };

    let ppp = ctx.pixels_per_point().max(0.1);
    unsafe {
        let v_x = GetSystemMetrics(SM_XVIRTUALSCREEN) as f32;
        let v_y = GetSystemMetrics(SM_YVIRTUALSCREEN) as f32;
        let prim_w = GetSystemMetrics(SM_CXSCREEN) as f32;
        let prim_h = GetSystemMetrics(SM_CYSCREEN) as f32;

        if prim_w > 0.0 && prim_h > 0.0 {
            let min = egui::pos2(-v_x / ppp, -v_y / ppp);
            let size = egui::vec2(prim_w / ppp, prim_h / ppp);
            Rect::from_min_size(min, size)
        } else {
            ctx.screen_rect()
        }
    }
}

impl GerenciadorConforto {
    pub fn exibir_ui(&mut self, ui: &mut Ui, icones: &BancoIcones) -> bool {
        let mut changed = false;

        let (toggled, reset, expanded) = cabecalho_card_com_toggle(
            ui,
            icones,
            "Âncoras Visuais",
            &mut self.ativo,
            "Restaurar âncoras visuais",
        );
        if reset {
            *self = Self::default();
        }
        changed |= toggled || reset;
        if !expanded {
            return changed;
        }
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("Guias fixas na tela");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let selected_name = self.tipo_ancora.nome();
                let combo_resp = egui::ComboBox::from_id_salt("cb_conforto_ancora")
                    .selected_text(selected_name)
                    .show_ui(ui, |ui| {
                        for option in [
                            TipoAncora::Nenhuma,
                            TipoAncora::PontosLaterais,
                            TipoAncora::CantosCabine,
                            TipoAncora::LinhaHorizonte,
                        ] {
                            changed |= opcao_selecionavel_acessivel(
                                ui,
                                &mut self.tipo_ancora,
                                option,
                                option.nome(),
                            )
                            .changed();
                        }
                    });
                registrar_leitura_ui(
                    ui,
                    &combo_resp.response,
                    format!("Guias fixas na tela, {}", selected_name),
                );
            });
        });

        ui.add_space(6.0);
        ui.scope(|ui| {
            ui.visuals_mut().selection.bg_fill = COR_BRANCO;
            changed |=
                checkbox_acessivel(ui, &mut self.vinheta_ativa, "Escurecer bordas da tela")
                    .changed();
        });

        if self.tipo_ancora != TipoAncora::Nenhuma || self.vinheta_ativa {
            ui.add_space(6.0);
            secao_avancada_acessivel(ui, "adv_conforto", "Opções avançadas", |ui| {
                if self.tipo_ancora != TipoAncora::Nenhuma {
                    rotulo_controle(ui, "Visibilidade das guias");
                    let mut op_ancora_pct = self.opacidade_ancora * 100.0;
                    if slider_com_caixa(ui, &mut op_ancora_pct, 15.0..=100.0, "%", 0) {
                        self.opacidade_ancora = op_ancora_pct / 100.0;
                        changed = true;
                    }
                    if self.vinheta_ativa {
                        ui.add_space(6.0);
                    }
                }

                if self.vinheta_ativa {
                    rotulo_controle(ui, "Área central livre");
                    let mut abertura_pct = self.abertura_vinheta * 100.0;
                    if slider_com_caixa(ui, &mut abertura_pct, 45.0..=88.0, "%", 0) {
                        self.abertura_vinheta = abertura_pct / 100.0;
                        changed = true;
                    }

                    ui.add_space(6.0);
                    rotulo_controle(ui, "Intensidade das bordas");
                    let mut op_vinheta_pct = self.opacidade_vinheta * 100.0;
                    if slider_com_caixa(ui, &mut op_vinheta_pct, 15.0..=85.0, "%", 0) {
                        self.opacidade_vinheta = op_vinheta_pct / 100.0;
                        changed = true;
                    }
                }
            });
        }

        changed
    }

    pub fn renderizar_overlay(&self, ctx: &Context) {
        if !self.ativo {
            return;
        }

        let monitor = primary_monitor_rect(ctx);
        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Background,
            egui::Id::new("ghost_conforto_cinetose"),
        ));

        if self.vinheta_ativa {
            self.draw_vignette(&painter, monitor);
        }

        if self.tipo_ancora != TipoAncora::Nenhuma {
            self.draw_anchors(&painter, monitor);
        }
    }

    fn draw_vignette(&self, painter: &egui::Painter, monitor: Rect) {
        let alpha = (self.opacidade_vinheta * 255.0).round().clamp(0.0, 230.0) as u8;
        let shadow_color = Color32::from_black_alpha(alpha);

        let inner_size = monitor.size() * self.abertura_vinheta.clamp(0.45, 0.90);
        let inner = Rect::from_center_size(monitor.center(), inner_size);

        painter.rect_filled(
            Rect::from_min_max(monitor.min, egui::pos2(monitor.max.x, inner.min.y)),
            0.0,
            shadow_color,
        );
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(monitor.min.x, inner.max.y), monitor.max),
            0.0,
            shadow_color,
        );
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(monitor.min.x, inner.min.y),
                egui::pos2(inner.min.x, inner.max.y),
            ),
            0.0,
            shadow_color,
        );
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(inner.max.x, inner.min.y),
                egui::pos2(monitor.max.x, inner.max.y),
            ),
            0.0,
            shadow_color,
        );

        for (i, factor) in [0.55_f32, 0.25_f32].iter().enumerate() {
            let soft_alpha = (alpha as f32 * factor).round() as u8;
            let inset = (i as f32 + 0.5) * 14.0;
            painter.rect_stroke(
                inner.shrink(inset),
                18.0,
                Stroke::new(14.0, Color32::from_black_alpha(soft_alpha)),
            );
        }
    }

    fn draw_anchors(&self, painter: &egui::Painter, monitor: Rect) {
        let alpha = (self.opacidade_ancora * 255.0).round().clamp(20.0, 255.0) as u8;
        let fill_color = Color32::from_white_alpha(alpha);
        let border_color = Color32::from_black_alpha(alpha);

        match self.tipo_ancora {
            TipoAncora::Nenhuma => {}
            TipoAncora::PontosLaterais => {
                let columns_x = [
                    monitor.min.x + 36.0,
                    monitor.min.x + 84.0,
                    monitor.max.x - 84.0,
                    monitor.max.x - 36.0,
                ];
                let rows = 5;
                for &x in &columns_x {
                    for i in 1..=rows {
                        let t = i as f32 / (rows + 1) as f32;
                        let y = monitor.min.y + monitor.height() * t;
                        let pos = egui::pos2(x, y);
                        painter.circle_filled(pos, 5.0, border_color);
                        painter.circle_filled(pos, 3.2, fill_color);
                    }
                }
            }
            TipoAncora::CantosCabine => {
                let margin = 28.0;
                let length = 64.0;
                let corners = [
                    (egui::pos2(monitor.min.x + margin, monitor.min.y + margin), 1.0, 1.0),
                    (egui::pos2(monitor.max.x - margin, monitor.min.y + margin), -1.0, 1.0),
                    (egui::pos2(monitor.min.x + margin, monitor.max.y - margin), 1.0, -1.0),
                    (egui::pos2(monitor.max.x - margin, monitor.max.y - margin), -1.0, -1.0),
                ];

                for (p, sx, sy) in corners {
                    let h = egui::pos2(p.x + length * sx, p.y);
                    let v = egui::pos2(p.x, p.y + length * sy);
                    painter.line_segment([p, h], Stroke::new(5.0, border_color));
                    painter.line_segment([p, v], Stroke::new(5.0, border_color));
                    painter.line_segment([p, h], Stroke::new(2.5, fill_color));
                    painter.line_segment([p, v], Stroke::new(2.5, fill_color));
                }
            }
            TipoAncora::LinhaHorizonte => {
                let y = monitor.center().y;
                let margin = 24.0;
                let dash_width = 72.0;

                let left = [
                    egui::pos2(monitor.min.x + margin, y),
                    egui::pos2(monitor.min.x + margin + dash_width, y),
                ];
                let right = [
                    egui::pos2(monitor.max.x - margin - dash_width, y),
                    egui::pos2(monitor.max.x - margin, y),
                ];

                for seg in [left, right] {
                    painter.line_segment(seg, Stroke::new(4.5, border_color));
                    painter.line_segment(seg, Stroke::new(2.0, fill_color));
                }
            }
        }
    }
}