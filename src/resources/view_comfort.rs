// src/viewComfort.rs
use egui::{Color32, Context, Order, Rect, Stroke, Ui};
use serde::{Deserialize, Serialize};
use crate::app::icons::BancoIcones;
use crate::app::theme::{cabecalho_card_com_reset, slider_com_caixa, COR_BRANCO};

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
            Self::CantosCabine => "Moldura de Cantos",
            Self::LinhaHorizonte => "Linha de Horizonte",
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

fn rect_monitor_principal(ctx: &Context) -> Rect {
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
        let mut mudou = false;

        if cabecalho_card_com_reset(
          ui,
          icones,
          "Redução de Cinetose",
          "Restaurar configurações de conforto visual",
        ) {
            *self = Self::default();
            mudou = true;
        }
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("Estado");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(if self.ativo { "Ligado" } else { "Desligado" });
                ui.scope(|ui| {
                    ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                    mudou |= ui.checkbox(&mut self.ativo, "").changed();
                });
            });
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Âncora Estática");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::ComboBox::from_id_salt("cb_conforto_ancora")
                    .selected_text(self.tipo_ancora.nome())
                    .show_ui(ui, |ui| {
                        for opcao in [
                            TipoAncora::Nenhuma,
                            TipoAncora::PontosLaterais,
                            TipoAncora::CantosCabine,
                            TipoAncora::LinhaHorizonte,
                        ] {
                            mudou |= ui
                                .selectable_value(&mut self.tipo_ancora, opcao, opcao.nome())
                                .changed();
                        }
                    });
            });
        });

        if self.tipo_ancora != TipoAncora::Nenhuma {
            ui.add_space(6.0);
            ui.label("Visibilidade das Âncoras");
            let mut op_ancora_pct = self.opacidade_ancora * 100.0;
            if slider_com_caixa(ui, &mut op_ancora_pct, 15.0..=100.0, "%", 0) {
                self.opacidade_ancora = op_ancora_pct / 100.0;
                mudou = true;
            }
        }

        ui.add_space(8.0);
        ui.scope(|ui| {
            ui.visuals_mut().selection.bg_fill = COR_BRANCO;
            mudou |= ui
                .checkbox(
                    &mut self.vinheta_ativa,
                    "Vinheta periférica (reduzir FOV)",
                )
                .changed();
        });

        if self.vinheta_ativa {
            ui.add_space(6.0);
            ui.label("Área Livre Central");
            let mut abertura_pct = self.abertura_vinheta * 100.0;
            if slider_com_caixa(ui, &mut abertura_pct, 45.0..=88.0, "%", 0) {
                self.abertura_vinheta = abertura_pct / 100.0;
                mudou = true;
            }

            ui.add_space(6.0);
            ui.label("Intensidade da Borda");
            let mut op_vinheta_pct = self.opacidade_vinheta * 100.0;
            if slider_com_caixa(ui, &mut op_vinheta_pct, 15.0..=85.0, "%", 0) {
                self.opacidade_vinheta = op_vinheta_pct / 100.0;
                mudou = true;
            }
        }

        mudou
    }

    pub fn renderizar_overlay(&self, ctx: &Context) {
        if !self.ativo {
            return;
        }

        let monitor = rect_monitor_principal(ctx);
        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Background,
            egui::Id::new("ghost_conforto_cinetose"),
        ));

        if self.vinheta_ativa {
            self.desenhar_vinheta(&painter, monitor);
        }

        if self.tipo_ancora != TipoAncora::Nenhuma {
            self.desenhar_ancoras(&painter, monitor);
        }
    }

    fn desenhar_vinheta(&self, painter: &egui::Painter, monitor: Rect) {
        let alpha = (self.opacidade_vinheta * 255.0).round().clamp(0.0, 230.0) as u8;
        let cor_sombra = Color32::from_black_alpha(alpha);

        let inner_size = monitor.size() * self.abertura_vinheta.clamp(0.45, 0.90);
        let inner = Rect::from_center_size(monitor.center(), inner_size);

        painter.rect_filled(
            Rect::from_min_max(monitor.min, egui::pos2(monitor.max.x, inner.min.y)),
            0.0,
            cor_sombra,
        );
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(monitor.min.x, inner.max.y), monitor.max),
            0.0,
            cor_sombra,
        );
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(monitor.min.x, inner.min.y),
                egui::pos2(inner.min.x, inner.max.y),
            ),
            0.0,
            cor_sombra,
        );
        painter.rect_filled(
            Rect::from_min_max(
                egui::pos2(inner.max.x, inner.min.y),
                egui::pos2(monitor.max.x, inner.max.y),
            ),
            0.0,
            cor_sombra,
        );

        for (i, fator) in [0.55_f32, 0.25_f32].iter().enumerate() {
            let a_suave = (alpha as f32 * fator).round() as u8;
            let recuo = (i as f32 + 0.5) * 14.0;
            painter.rect_stroke(
                inner.shrink(recuo),
                18.0,
                Stroke::new(14.0, Color32::from_black_alpha(a_suave)),
            );
        }
    }

    fn desenhar_ancoras(&self, painter: &egui::Painter, monitor: Rect) {
        let alpha = (self.opacidade_ancora * 255.0).round().clamp(20.0, 255.0) as u8;
        let cor_principal = Color32::from_white_alpha(alpha);
        let cor_borda = Color32::from_black_alpha(alpha);

        match self.tipo_ancora {
            TipoAncora::Nenhuma => {}
            TipoAncora::PontosLaterais => {
                let colunas_x = [
                    monitor.min.x + 36.0,
                    monitor.min.x + 84.0,
                    monitor.max.x - 84.0,
                    monitor.max.x - 36.0,
                ];
                let linhas = 5;
                for &x in &colunas_x {
                    for i in 1..=linhas {
                        let t = i as f32 / (linhas + 1) as f32;
                        let y = monitor.min.y + monitor.height() * t;
                        let pos = egui::pos2(x, y);
                        painter.circle_filled(pos, 5.0, cor_borda);
                        painter.circle_filled(pos, 3.2, cor_principal);
                    }
                }
            }
            TipoAncora::CantosCabine => {
                let m = 28.0;
                let comp = 64.0;
                let cantos = [
                    (egui::pos2(monitor.min.x + m, monitor.min.y + m), 1.0, 1.0),
                    (egui::pos2(monitor.max.x - m, monitor.min.y + m), -1.0, 1.0),
                    (egui::pos2(monitor.min.x + m, monitor.max.y - m), 1.0, -1.0),
                    (egui::pos2(monitor.max.x - m, monitor.max.y - m), -1.0, -1.0),
                ];

                for (p, sx, sy) in cantos {
                    let h = egui::pos2(p.x + comp * sx, p.y);
                    let v = egui::pos2(p.x, p.y + comp * sy);
                    painter.line_segment([p, h], Stroke::new(5.0, cor_borda));
                    painter.line_segment([p, v], Stroke::new(5.0, cor_borda));
                    painter.line_segment([p, h], Stroke::new(2.5, cor_principal));
                    painter.line_segment([p, v], Stroke::new(2.5, cor_principal));
                }
            }
            TipoAncora::LinhaHorizonte => {
                let y = monitor.center().y;
                let margem = 24.0;
                let largura_traco = 72.0;

                let esq = [
                    egui::pos2(monitor.min.x + margem, y),
                    egui::pos2(monitor.min.x + margem + largura_traco, y),
                ];
                let dir = [
                    egui::pos2(monitor.max.x - margem - largura_traco, y),
                    egui::pos2(monitor.max.x - margem, y),
                ];

                for seg in [esq, dir] {
                    painter.line_segment(seg, Stroke::new(4.5, cor_borda));
                    painter.line_segment(seg, Stroke::new(2.0, cor_principal));
                }
            }
        }
    }
}