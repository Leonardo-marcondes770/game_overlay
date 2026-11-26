//! Center-screen reference crosshair overlay and simplified configuration card.

use egui::{Color32, Context, Order, Pos2, Rect, RichText, Stroke, Ui};
use serde::{Deserialize, Serialize};

use crate::app::icons::BancoIcones;
use crate::app::theme::{
    cabecalho_card_com_toggle, checkbox_acessivel, opcao_selecionavel_acessivel,
    opcao_selecionavel_rich_acessivel, registrar_leitura_ui, rotulo_controle,
    secao_avancada_acessivel, slider_com_caixa, COR_BRANCO, COR_CIANO, COR_DESTAQUE_AZUL,
    COR_PERIGO,
};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FormatoMira {
    Ponto,
    Cruz,
    Circulo,
    CruzComPonto,
}

impl FormatoMira {
    pub fn nome(&self) -> &'static str {
        match self {
            Self::Ponto => "Ponto",
            Self::Cruz => "Cruz",
            Self::Circulo => "Círculo",
            Self::CruzComPonto => "Cruz + Ponto",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum CorMira {
    Branco,
    Ciano,
    Azul,
    Vermelho,
}

impl CorMira {
    pub fn nome(&self) -> &'static str {
        match self {
            Self::Branco => "Branco",
            Self::Ciano => "Ciano",
            Self::Azul => "Azul",
            Self::Vermelho => "Vermelho",
        }
    }

    pub fn color32(&self) -> Color32 {
        match self {
            Self::Branco => COR_BRANCO,
            Self::Ciano => COR_CIANO,
            Self::Azul => COR_DESTAQUE_AZUL,
            Self::Vermelho => COR_PERIGO,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GerenciadorMira {
    pub ativo: bool,
    pub formato: FormatoMira,
    pub cor: CorMira,
    pub tamanho: f32,
    pub espessura: f32,
    pub abertura: f32,
    pub contorno_alto_contraste: bool,
}

impl Default for GerenciadorMira {
    fn default() -> Self {
        Self {
            ativo: false,
            formato: FormatoMira::CruzComPonto,
            cor: CorMira::Branco,
            tamanho: 12.0,
            espessura: 2.5,
            abertura: 4.0,
            contorno_alto_contraste: true,
        }
    }
}

fn primary_monitor_center(ctx: &Context) -> Pos2 {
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
            Rect::from_min_size(min, size).center()
        } else {
            ctx.screen_rect().center()
        }
    }
}

impl GerenciadorMira {
    pub fn exibir_ui(&mut self, ui: &mut Ui, icones: &BancoIcones) -> bool {
        let mut changed = false;

        let (toggled, reset, expanded) = cabecalho_card_com_toggle(
            ui,
            icones,
            "Mira na Tela",
            &mut self.ativo,
            "Restaurar mira padrão",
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
            ui.label("Formato");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let selected_name = self.formato.nome();
                let combo_resp = egui::ComboBox::from_id_salt("cb_mira_formato")
                    .selected_text(selected_name)
                    .show_ui(ui, |ui| {
                        for option in [
                            FormatoMira::Ponto,
                            FormatoMira::Cruz,
                            FormatoMira::Circulo,
                            FormatoMira::CruzComPonto,
                        ] {
                            changed |= opcao_selecionavel_acessivel(
                                ui,
                                &mut self.formato,
                                option,
                                option.nome(),
                            )
                            .changed();
                        }
                    });
                registrar_leitura_ui(
                    ui,
                    &combo_resp.response,
                    format!("Formato da mira, {}", selected_name),
                );
            });
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Cor");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let selected_name = self.cor.nome();
                let combo_resp = egui::ComboBox::from_id_salt("cb_mira_cor")
                    .selected_text(RichText::new(selected_name).color(self.cor.color32()))
                    .show_ui(ui, |ui| {
                        for option in [
                            CorMira::Branco,
                            CorMira::Ciano,
                            CorMira::Azul,
                            CorMira::Vermelho,
                        ] {
                            changed |= opcao_selecionavel_rich_acessivel(
                                ui,
                                &mut self.cor,
                                option,
                                RichText::new(option.nome()).color(option.color32()),
                                option.nome(),
                            )
                            .changed();
                        }
                    });
                registrar_leitura_ui(
                    ui,
                    &combo_resp.response,
                    format!("Cor da mira, {}", selected_name),
                );
            });
        });

        ui.add_space(6.0);
        rotulo_controle(ui, "Tamanho");
        changed |= slider_com_caixa(ui, &mut self.tamanho, 3.0..=40.0, " px", 0);

        ui.add_space(6.0);
        secao_avancada_acessivel(ui, "adv_mira", "Opções avançadas", |ui| {
            if self.formato != FormatoMira::Ponto {
                rotulo_controle(ui, "Espessura do traço");
                changed |= slider_com_caixa(ui, &mut self.espessura, 1.0..=8.0, " px", 1);
                ui.add_space(6.0);
            }

            if matches!(self.formato, FormatoMira::Cruz | FormatoMira::CruzComPonto) {
                rotulo_controle(ui, "Abertura central");
                changed |= slider_com_caixa(ui, &mut self.abertura, 0.0..=24.0, " px", 0);
                ui.add_space(6.0);
            }

            ui.scope(|ui| {
                ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                changed |= checkbox_acessivel(
                    ui,
                    &mut self.contorno_alto_contraste,
                    "Borda preta para destaque",
                )
                .changed();
            });
        });

        changed
    }

    pub fn renderizar_overlay(&self, ctx: &Context) {
        if !self.ativo {
            return;
        }

        let center = primary_monitor_center(ctx);
        let color = self.cor.color32();
        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Foreground,
            egui::Id::new("ghost_mira_auxiliar"),
        ));

        match self.formato {
            FormatoMira::Ponto => {
                let radius = (self.tamanho * 0.5).max(2.0);
                if self.contorno_alto_contraste {
                    painter.circle_filled(center, radius + 1.5, Color32::BLACK);
                }
                painter.circle_filled(center, radius, color);
            }
            FormatoMira::Circulo => {
                let radius = self.tamanho.max(4.0);
                if self.contorno_alto_contraste {
                    painter.circle_stroke(
                        center,
                        radius,
                        Stroke::new(self.espessura + 2.5, Color32::BLACK),
                    );
                }
                painter.circle_stroke(center, radius, Stroke::new(self.espessura, color));
            }
            FormatoMira::Cruz | FormatoMira::CruzComPonto => {
                let gap = self.abertura;
                let len = self.tamanho;
                let segments = [
                    (
                        egui::pos2(center.x, center.y - gap - len),
                        egui::pos2(center.x, center.y - gap),
                    ),
                    (
                        egui::pos2(center.x, center.y + gap),
                        egui::pos2(center.x, center.y + gap + len),
                    ),
                    (
                        egui::pos2(center.x - gap - len, center.y),
                        egui::pos2(center.x - gap, center.y),
                    ),
                    (
                        egui::pos2(center.x + gap, center.y),
                        egui::pos2(center.x + gap + len, center.y),
                    ),
                ];

                if self.contorno_alto_contraste {
                    let outline = Stroke::new(self.espessura + 2.5, Color32::BLACK);
                    for (a, b) in segments {
                        let dir = (b - a).normalized();
                        painter.line_segment([a - dir, b + dir], outline);
                    }
                }

                let stroke = Stroke::new(self.espessura, color);
                for (a, b) in segments {
                    painter.line_segment([a, b], stroke);
                }

                if self.formato == FormatoMira::CruzComPonto {
                    let dot_radius = (self.espessura * 0.85).max(2.0);
                    if self.contorno_alto_contraste {
                        painter.circle_filled(center, dot_radius + 1.5, Color32::BLACK);
                    }
                    painter.circle_filled(center, dot_radius, color);
                }
            }
        }
    }
}