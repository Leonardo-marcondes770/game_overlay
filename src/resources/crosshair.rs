// src/crosshair.rs
use egui::{Color32, Context, Order, Pos2, Rect, RichText, Stroke, Ui};
use serde::{Deserialize, Serialize};
use crate::app::icons::BancoIcones;
use crate::app::theme::{
    cabecalho_card_com_reset, slider_com_caixa, COR_BRANCO, COR_DESTAQUE_AZUL, COR_PERIGO,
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
            Self::Branco => Color32::WHITE,
            Self::Ciano => COR_BRANCO,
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

fn centro_monitor_principal(ctx: &Context) -> Pos2 {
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
        let mut mudou = false;

        if cabecalho_card_com_reset(
          ui,
          icones,
          "Mira de Referência Central",
          "Restaurar configurações da mira de referência",
        ) {
            *self = Self::default();
            mudou = true;
        }
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("Estado");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(if self.ativo { "Ligada" } else { "Desligada" });
                ui.scope(|ui| {
                    ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                    mudou |= ui.checkbox(&mut self.ativo, "").changed();
                });
            });
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Formato");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::ComboBox::from_id_salt("cb_mira_formato")
                    .selected_text(self.formato.nome())
                    .show_ui(ui, |ui| {
                        for opcao in [
                            FormatoMira::Ponto,
                            FormatoMira::Cruz,
                            FormatoMira::Circulo,
                            FormatoMira::CruzComPonto,
                        ] {
                            mudou |= ui
                                .selectable_value(&mut self.formato, opcao, opcao.nome())
                                .changed();
                        }
                    });
            });
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Cor");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::ComboBox::from_id_salt("cb_mira_cor")
                    .selected_text(RichText::new(self.cor.nome()).color(self.cor.color32()))
                    .show_ui(ui, |ui| {
                        for opcao in [
                            CorMira::Branco,
                            CorMira::Ciano,
                            CorMira::Azul,
                            CorMira::Vermelho,
                        ] {
                            mudou |= ui
                                .selectable_value(
                                    &mut self.cor,
                                    opcao,
                                    RichText::new(opcao.nome()).color(opcao.color32()),
                                )
                                .changed();
                        }
                    });
            });
        });

        ui.add_space(6.0);
        ui.label("Tamanho");
        mudou |= slider_com_caixa(ui, &mut self.tamanho, 3.0..=40.0, " px", 0);

        if self.formato != FormatoMira::Ponto {
            ui.add_space(6.0);
            ui.label("Espessura");
            mudou |= slider_com_caixa(ui, &mut self.espessura, 1.0..=8.0, " px", 1);
        }

        if matches!(self.formato, FormatoMira::Cruz | FormatoMira::CruzComPonto) {
            ui.add_space(6.0);
            ui.label("Abertura Central");
            mudou |= slider_com_caixa(ui, &mut self.abertura, 0.0..=24.0, " px", 0);
        }

        ui.add_space(6.0);
        ui.scope(|ui| {
            ui.visuals_mut().selection.bg_fill = COR_BRANCO;
            mudou |= ui
                .checkbox(
                    &mut self.contorno_alto_contraste,
                    "Contorno preto de alto contraste",
                )
                .changed();
        });

        mudou
    }

    pub fn renderizar_overlay(&self, ctx: &Context) {
        if !self.ativo {
            return;
        }

        let centro = centro_monitor_principal(ctx);
        let cor = self.cor.color32();
        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Foreground,
            egui::Id::new("ghost_mira_auxiliar"),
        ));

        match self.formato {
            FormatoMira::Ponto => {
                let raio = (self.tamanho * 0.5).max(2.0);
                if self.contorno_alto_contraste {
                    painter.circle_filled(centro, raio + 1.5, Color32::BLACK);
                }
                painter.circle_filled(centro, raio, cor);
            }
            FormatoMira::Circulo => {
                let raio = self.tamanho.max(4.0);
                if self.contorno_alto_contraste {
                    painter.circle_stroke(
                        centro,
                        raio,
                        Stroke::new(self.espessura + 2.5, Color32::BLACK),
                    );
                }
                painter.circle_stroke(centro, raio, Stroke::new(self.espessura, cor));
            }
            FormatoMira::Cruz | FormatoMira::CruzComPonto => {
                let gap = self.abertura;
                let len = self.tamanho;
                let segmentos = [
                    (
                        egui::pos2(centro.x, centro.y - gap - len),
                        egui::pos2(centro.x, centro.y - gap),
                    ),
                    (
                        egui::pos2(centro.x, centro.y + gap),
                        egui::pos2(centro.x, centro.y + gap + len),
                    ),
                    (
                        egui::pos2(centro.x - gap - len, centro.y),
                        egui::pos2(centro.x - gap, centro.y),
                    ),
                    (
                        egui::pos2(centro.x + gap, centro.y),
                        egui::pos2(centro.x + gap + len, centro.y),
                    ),
                ];

                if self.contorno_alto_contraste {
                    let stroke_borda = Stroke::new(self.espessura + 2.5, Color32::BLACK);
                    for (a, b) in segmentos {
                        let dir = (b - a).normalized();
                        painter.line_segment([a - dir, b + dir], stroke_borda);
                    }
                }

                let stroke_mira = Stroke::new(self.espessura, cor);
                for (a, b) in segmentos {
                    painter.line_segment([a, b], stroke_mira);
                }

                if self.formato == FormatoMira::CruzComPonto {
                    let raio_ponto = (self.espessura * 0.85).max(2.0);
                    if self.contorno_alto_contraste {
                        painter.circle_filled(centro, raio_ponto + 1.5, Color32::BLACK);
                    }
                    painter.circle_filled(centro, raio_ponto, cor);
                }
            }
        }
    }
}