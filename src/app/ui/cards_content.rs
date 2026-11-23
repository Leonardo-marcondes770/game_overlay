use egui::{Align, Color32, Context, Layout, RichText, Ui};
use crate::app::theme::{
    cabecalho_card_com_reset, frame_card, slider_com_caixa, COR_BRANCO,
};
use crate::app::{CardFuncao, GhostOverlayApp, Icone};
use crate::system::config::AppConfig;
use crate::resources::crosshair::GerenciadorMira;
use crate::resources::filters::{self, ModoDaltonismo};
use crate::resources::view_comfort::GerenciadorConforto;

impl GhostOverlayApp {
    pub(super) fn desenhar_conteudo_card(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        card_tipo: CardFuncao,
        mudou_video: &mut bool,
    ) {
        let padrao = AppConfig::default();

        match card_tipo {
            CardFuncao::AjustesImagem => {
                if cabecalho_card_com_reset(
                    ui,
                    &self.icones,
                    "Ajustes de Exibição Visual",
                    "Restaurar contraste, saturação e brilho",
                ) {
                    self.config.contraste = padrao.contraste;
                    self.config.saturacao = padrao.saturacao;
                    self.config.brilho = padrao.brilho;
                    *mudou_video = true;
                }
                ui.add_space(8.0);

                ui.label("Contraste");
                *mudou_video |=
                    slider_com_caixa(ui, &mut self.config.contraste, 0.3..=2.0, "", 2);

                ui.add_space(6.0);
                ui.label("Saturação");
                *mudou_video |=
                    slider_com_caixa(ui, &mut self.config.saturacao, 0.0..=3.0, "", 2);

                ui.add_space(6.0);
                ui.label("Brilho");
                *mudou_video |=
                    slider_com_caixa(ui, &mut self.config.brilho, -0.5..=0.5, "", 2);
            }
            CardFuncao::FiltroDaltonismo => {
                if cabecalho_card_com_reset(
                    ui,
                    &self.icones,
                    "Filtros para Daltonismo",
                    "Restaurar filtro de daltonismo",
                ) {
                    self.config.filtro_atual = padrao.filtro_atual;
                    self.config.intensidade = padrao.intensidade;
                    *mudou_video = true;
                }
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label("Perfil Cromático");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("cb_filtro")
                            .selected_text(match self.config.filtro_atual {
                                ModoDaltonismo::Desativado => "Nenhum",
                                ModoDaltonismo::Protanopia => "Protanopia",
                                ModoDaltonismo::Deuteranopia => "Deuteranopia",
                                ModoDaltonismo::Tritanopia => "Tritanopia",
                                ModoDaltonismo::Acromatopsia => "Acromatopsia",
                            })
                            .show_ui(ui, |ui| {
                                *mudou_video |= ui
                                    .selectable_value(
                                        &mut self.config.filtro_atual,
                                        ModoDaltonismo::Desativado,
                                        "Nenhum",
                                    )
                                    .changed();
                                *mudou_video |= ui
                                    .selectable_value(
                                        &mut self.config.filtro_atual,
                                        ModoDaltonismo::Protanopia,
                                        "Protanopia",
                                    )
                                    .changed();
                                *mudou_video |= ui
                                    .selectable_value(
                                        &mut self.config.filtro_atual,
                                        ModoDaltonismo::Deuteranopia,
                                        "Deuteranopia",
                                    )
                                    .changed();
                                *mudou_video |= ui
                                    .selectable_value(
                                        &mut self.config.filtro_atual,
                                        ModoDaltonismo::Tritanopia,
                                        "Tritanopia",
                                    )
                                    .changed();
                                *mudou_video |= ui
                                    .selectable_value(
                                        &mut self.config.filtro_atual,
                                        ModoDaltonismo::Acromatopsia,
                                        "Acromatopsia",
                                    )
                                    .changed();
                            });
                    });
                });

                if self.config.filtro_atual != ModoDaltonismo::Desativado {
                    ui.add_space(8.0);
                    ui.label("Intensidade");
                    let mut int_pct = self.config.intensidade * 100.0;
                    if slider_com_caixa(ui, &mut int_pct, 0.0..=100.0, "%", 0) {
                        self.config.intensidade = int_pct / 100.0;
                        *mudou_video = true;
                    }
                }
            }
            CardFuncao::LimitadorAudio => {
                if cabecalho_card_com_reset(
                    ui,
                    &self.icones,
                    "Limitador de Pico Sonoro",
                    "Restaurar limitador de áudio",
                ) {
                    self.config.limitador_ligado = padrao.limitador_ligado;
                    self.config.limite_volume = padrao.limite_volume;
                    self.audio.set_ativo(self.config.limitador_ligado);
                    self.audio.set_limite(self.config.limite_volume);
                    self.salvar_estado_no_perfil_atual();
                }
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label("Estado");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(if self.config.limitador_ligado {
                            "Ligado"
                        } else {
                            "Desligado"
                        });
                        ui.scope(|ui| {
                            ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                            if ui
                                .checkbox(&mut self.config.limitador_ligado, "")
                                .changed()
                            {
                                self.audio.set_ativo(self.config.limitador_ligado);
                                self.salvar_estado_no_perfil_atual();
                            }
                        });
                    });
                });

                ui.add_space(8.0);
                ui.label("Limite Máximo de Volume");
                let mut limite_pct = self.config.limite_volume * 100.0;
                if slider_com_caixa(ui, &mut limite_pct, 5.0..=95.0, "%", 0) {
                    self.config.limite_volume = limite_pct / 100.0;
                    self.audio.set_limite(self.config.limite_volume);
                    self.salvar_estado_no_perfil_atual();
                }
            }
            CardFuncao::MiraAuxiliar => {
                if self.mira.exibir_ui(ui, &self.icones) {
                    self.salvar_estado_no_perfil_atual();
                }
            }
            CardFuncao::Lupa => {
                let mut mudou_lupa = false;
                if self.lupa.exibir_ui(ui, &self.icones, &mut mudou_lupa) {
                    self.modo_menu_interativo = false;
                }
                if mudou_lupa {
                    self.salvar_estado_no_perfil_atual();
                }
            }
            CardFuncao::LeitorTela => {
                let mut mudou_leitor = false;
                if self
                    .leitor
                    .exibir_ui(ui, ctx, &self.icones, &mut mudou_leitor)
                {
                    self.modo_menu_interativo = false;
                }
                if mudou_leitor {
                    self.salvar_estado_no_perfil_atual();
                }
            }
            CardFuncao::ConfortoVisual => {
                if self.conforto.exibir_ui(ui, &self.icones) {
                    self.salvar_estado_no_perfil_atual();
                }
            }
        }
    }

    pub(super) fn renderizar_aba_guia(&self, ui: &mut Ui) {
        frame_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(
                RichText::new("Atalhos e Controles")
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(8.0);
            ui.label("- Shift + F11: Oculta ou exibe este menu sobre o jogo.");
            ui.label(
                "- Logo Flutuante: Ao minimizar, arraste a logo pela tela, clique esquerdo para abrir o menu ou clique direito para escondê-la.",
            );
            ui.label(
                "- Perfis Dinâmicos: Crie presets em '+ Novo Perfil', renomeie, organize módulos arrastando qualquer área do card em 'Editar Cards' ou exclua perfis.",
            );
            ui.label("- Reset por Módulo: Restaura os padrões apenas daquele recurso.");
            ui.label(
                "- Sliders: Arraste a barra ou clique no campo numérico ao lado para digitar um valor exato.",
            );
            ui.label(
                "- Bordas da Janela: Arraste qualquer canto ou borda para redimensionar o painel.",
            );
        });
    }

    pub(super) fn renderizar_aba_config(&mut self, ui: &mut Ui) {
        frame_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(
                RichText::new("Gerenciamento do Software")
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(8.0);

            ui.scope(|ui| {
                ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                ui.checkbox(
                    &mut self.config.mostrar_logo_flutuante,
                    "Minimizar para logo flutuante na tela",
                );
            });
            ui.label("Quando oculta, pressione Shift + F11 para reabrir o menu.");

            ui.add_space(12.0);
            ui.label("Caminho do arquivo de configuração:");
            ui.monospace("%APPDATA%/GhostOverlay/config.json");
            ui.add_space(16.0);

            ui.horizontal(|ui| {
                if self
                    .icones
                    .botao_icone_texto(ui, Icone::Reset, 15.0, COR_BRANCO, "Resetar Tudo")
                    .clicked()
                {
                    self.config = AppConfig::default();
                    filters::atualizar_filtros(
                        self.config.filtro_atual,
                        self.config.brilho,
                        self.config.contraste,
                        self.config.saturacao,
                        self.config.intensidade,
                    );
                    self.audio.set_ativo(false);
                    self.leitor.ativo = false;
                    self.leitor.regiao_selecionada = None;
                    self.leitor.texto_extraido =
                        String::from("Nenhum texto processado ainda.");
                    self.lupa.ativo = false;
                    self.mira = GerenciadorMira::default();
                    self.conforto = GerenciadorConforto::default();
                    self.restaurar_ordem_cards_perfil();
                    self.salvar_estado_no_perfil_atual();
                }

                ui.add_space(12.0);

                if self
                    .icones
                    .botao_icone_texto(
                        ui,
                        Icone::Fechar,
                        15.0,
                        COR_BRANCO,
                        "Fechar Software",
                    )
                    .clicked()
                {
                    self.deve_fechar = true;
                }
            });
        });
    }
}