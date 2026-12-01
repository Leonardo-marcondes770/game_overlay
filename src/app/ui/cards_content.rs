//! Module card body controls with dedicated ON/OFF toggles, keyboard focus support,
//! built-in overlay UI screen-reader controls, configurable hotkeys, profile sharing,
//! and guide documentation.

use std::sync::{Arc, Mutex};

use egui::{Align, Color32, Context, Id, Key, Layout, RichText, Ui};

use crate::app::profile::{
    escrever_texto_area_transferencia, ler_texto_area_transferencia,
    selecionar_caminho_abrir_perfil, selecionar_caminho_salvar_perfil, ConfigAjustesImagem,
    ConfigFiltroDaltonismo, PerfilJogo,
};
use crate::app::theme::{
    botao_acessivel, cabecalho_card_com_toggle, checkbox_acessivel, enfileirar_fala_ui,
    escopo_card_greyed, frame_card, opcao_selecionavel_acessivel, registrar_leitura_ui,
    rotulo_controle, secao_avancada_acessivel, sense_focavel, slider_com_caixa, texto_acessivel,
    COR_BRANCO, COR_CIANO, COR_FUNDO_INPUT, COR_PERIGO,
};
use crate::app::{CardFuncao, GhostOverlayApp, Icone};
use crate::resources::crosshair::GerenciadorMira;
use crate::resources::filters::ModoDaltonismo;
use crate::resources::view_comfort::GerenciadorConforto;
use crate::system::hotkeys::{AcaoAtalho, ConfigAtalhos};

#[derive(Clone, Default)]
struct EstadoTransferenciaPerfil {
    perfil_exportar_idx: Option<usize>,
    codigo_gerado: String,
    codigo_importar: String,
    mensagem_status: Option<(String, bool)>,
    dialogo_aberto: bool,
}

enum ResultadoDialogoArquivo {
    SalvarConcluido(Result<String, String>),
    AbrirConcluido(Result<PerfilJogo, String>),
    Cancelado,
}

impl GhostOverlayApp {
    pub(super) fn desenhar_conteudo_card(
        &mut self,
        ui: &mut Ui,
        ctx: &Context,
        card_tipo: CardFuncao,
        mudou_video: &mut bool,
    ) {
        let greyed_out = !self.config.overlay_ativo && self.is_module_active(card_tipo);

        escopo_card_greyed(ui, greyed_out, |ui| match card_tipo {
            CardFuncao::AjustesImagem => {
                let mut img = self.perfis[self.perfil_atual].imagem;
                let (toggled, reset, expanded) = cabecalho_card_com_toggle(
                    ui,
                    &self.icones,
                    card_tipo.titulo(),
                    &mut img.imagem_ativa,
                    "Restaurar ajustes de imagem",
                );
                if reset {
                    img = ConfigAjustesImagem::default();
                }
                if toggled || reset {
                    *mudou_video = true;
                }
                if expanded {
                    ui.add_space(8.0);

                    rotulo_controle(ui, "Brilho");
                    *mudou_video |= slider_com_caixa(ui, &mut img.brilho, -0.5..=0.5, "", 2);

                    ui.add_space(6.0);
                    rotulo_controle(ui, "Contraste");
                    *mudou_video |= slider_com_caixa(ui, &mut img.contraste, 0.3..=2.0, "", 2);

                    ui.add_space(6.0);
                    rotulo_controle(ui, "Saturação");
                    *mudou_video |= slider_com_caixa(ui, &mut img.saturacao, 0.0..=3.0, "", 2);
                }

                self.perfis[self.perfil_atual].imagem = img;
                if *mudou_video {
                    self.aplicar_filtros_visuais();
                    self.salvar_estado_no_perfil_atual();
                }
            }
            CardFuncao::FiltroDaltonismo => {
                let mut dalt = self.perfis[self.perfil_atual].daltonismo;
                let (toggled, reset, expanded) = cabecalho_card_com_toggle(
                    ui,
                    &self.icones,
                    card_tipo.titulo(),
                    &mut dalt.filtro_ativo,
                    "Restaurar filtro de daltonismo",
                );
                if reset {
                    dalt = ConfigFiltroDaltonismo::default();
                }
                if toggled || reset {
                    *mudou_video = true;
                }
                if expanded {
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        ui.label("Tipo de filtro");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let selected_name = match dalt.filtro_atual {
                                ModoDaltonismo::Desativado => "Nenhum",
                                ModoDaltonismo::Protanopia => "Protanopia",
                                ModoDaltonismo::Deuteranopia => "Deuteranopia",
                                ModoDaltonismo::Tritanopia => "Tritanopia",
                                ModoDaltonismo::Acromatopsia => "Acromatopsia",
                            };
                            let combo_resp = egui::ComboBox::from_id_salt("cb_filtro")
                                .selected_text(selected_name)
                                .show_ui(ui, |ui| {
                                    *mudou_video |= opcao_selecionavel_acessivel(
                                        ui,
                                        &mut dalt.filtro_atual,
                                        ModoDaltonismo::Desativado,
                                        "Nenhum",
                                    )
                                    .changed();
                                    *mudou_video |= opcao_selecionavel_acessivel(
                                        ui,
                                        &mut dalt.filtro_atual,
                                        ModoDaltonismo::Protanopia,
                                        "Protanopia",
                                    )
                                    .changed();
                                    *mudou_video |= opcao_selecionavel_acessivel(
                                        ui,
                                        &mut dalt.filtro_atual,
                                        ModoDaltonismo::Deuteranopia,
                                        "Deuteranopia",
                                    )
                                    .changed();
                                    *mudou_video |= opcao_selecionavel_acessivel(
                                        ui,
                                        &mut dalt.filtro_atual,
                                        ModoDaltonismo::Tritanopia,
                                        "Tritanopia",
                                    )
                                    .changed();
                                    *mudou_video |= opcao_selecionavel_acessivel(
                                        ui,
                                        &mut dalt.filtro_atual,
                                        ModoDaltonismo::Acromatopsia,
                                        "Acromatopsia",
                                    )
                                    .changed();
                                });
                            registrar_leitura_ui(
                                ui,
                                &combo_resp.response,
                                format!("Tipo de filtro de daltonismo, {}", selected_name),
                            );
                        });
                    });

                    ui.add_space(6.0);
                    secao_avancada_acessivel(
                        ui,
                        "adv_daltonismo",
                        "Opções avançadas",
                        |ui| {
                            rotulo_controle(ui, "Intensidade do filtro");
                            let mut int_pct = dalt.intensidade * 100.0;
                            if slider_com_caixa(ui, &mut int_pct, 0.0..=100.0, "%", 0) {
                                dalt.intensidade = int_pct / 100.0;
                                *mudou_video = true;
                            }
                        },
                    );
                }

                self.perfis[self.perfil_atual].daltonismo = dalt;
                if *mudou_video {
                    self.aplicar_filtros_visuais();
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
            CardFuncao::LeitorFixo => {
                let mut mudou_leitor = false;
                if self
                    .leitor
                    .exibir_ui_fixo(ui, ctx, &self.icones, &mut mudou_leitor)
                {
                    self.modo_menu_interativo = false;
                }
                if mudou_leitor {
                    self.salvar_estado_no_perfil_atual();
                }
            }
            CardFuncao::LeitorMouse => {
                let mut mudou_leitor = false;
                if self
                    .leitor
                    .exibir_ui_mouse(ui, ctx, &self.icones, &mut mudou_leitor)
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
        });
    }

    pub(super) fn renderizar_aba_guia(&self, ui: &mut Ui) {
        let atalho_menu = self.config.atalhos.abrir_fechar_overlay.descricao_falada();
        let atalho_toggle = self.config.atalhos.desativar_overlay.descricao_falada();
        let atalho_perfil_ant = self.config.atalhos.perfil_anterior.descricao_falada();
        let atalho_perfil_prox = self.config.atalhos.proximo_perfil.descricao_falada();
        let atalho_leitor_ui = self.config.atalhos.leitor_interface.descricao_falada();

        let texto_disclaimer_1 = "O GhostOverlay atua apenas como uma camada visual e de leitura de tela sobre o Windows, sem alterar arquivos ou a memória dos jogos. Mesmo assim, sistemas anti-cheat e os Termos de Serviço de alguns jogos online e competitivos podem restringir overlays de terceiros ou ferramentas de assistência visual, como Mira na Tela, Lupa e captura de tela.";
        let texto_disclaimer_2 = "Antes de usar o aplicativo em jogos online, verifique as regras e políticas do jogo. O uso em jogos online é de responsabilidade do usuário e pode resultar em bloqueio do overlay, suspensão ou banimento da conta.";

        let itens_uso = [
            format!(
                "Abrir ou fechar overlay ({}): Mostra ou minimiza este painel sobre o jogo.",
                atalho_menu
            ),
            format!(
                "Ativar ou desativar overlay ({}): Liga ou pausa todos os módulos ativos sem fechar o programa.",
                atalho_toggle
            ),
            format!(
                "Alternar entre perfis ({} e {}): Navega rapidamente pelos perfis configurados.",
                atalho_perfil_ant, atalho_perfil_prox
            ),
            format!(
                "Leitor da interface ({}): Ativa ou desativa a narração automática dos controles do próprio overlay.",
                atalho_leitor_ui
            ),
            "Atalhos por módulo: Em Configurações, você pode definir teclas globais para ligar ou desligar cada recurso individualmente durante o jogo.".to_string(),
            "Modo de exibição do jogo: Para que o overlay apareça sobre o jogo, utilize o modo Tela Cheia sem Bordas (Borderless) ou Modo Janela. Jogos em Tela Cheia Exclusiva podem ocultar janelas transparentes.".to_string(),
            "Perfis e organização: Crie perfis por jogo, reordene ou oculte cards no modo de edição da barra lateral e exporte ou importe configurações por arquivo .json ou código compartilhável.".to_string(),
            "Navegação por teclado: Use Tab e Shift mais Tab para percorrer os controles, Enter ou Espaço para ativar ou expandir seções, setas para ajustar valores, Ctrl mais 1 a 9 para selecionar perfis e Ctrl mais P, G ou K para alternar entre Perfis, Guia e Configurações.".to_string(),
        ];

        let itens_modulos = [
            "Ajustes de Imagem: Controla brilho, contraste e saturação da tela em tempo real.",
            "Filtro de Daltonismo: Aplica correção de cores para Protanopia, Deuteranopia, Tritanopia e Acromatopsia com intensidade ajustável.",
            "Mira na Tela: Exibe uma mira auxiliar fixa e personalizável no centro da tela.",
            "Lupa: Amplia a região ao redor do cursor ou uma área fixa, com filtro para pixel art.",
            "Leitor Fixo e Leitor de Mouse: Capturam textos da tela via OCR e fazem a leitura em voz alta, com opção de tradução.",
            "Âncoras Visuais: Exibe guias estáticas na tela e vinheta periférica para ajudar a reduzir cinetose (enjoo de movimento).",
        ];

        let cor_alerta = Color32::from_rgb(245, 190, 65);
        let fundo_alerta = Color32::from_rgba_unmultiplied(245, 180, 50, 16);

        // 1. Disclaimer de uso em jogos online
        egui::Frame::none()
            .fill(fundo_alerta)
            .rounding(egui::Rounding::same(8.0))
            .stroke(egui::Stroke::new(1.5, cor_alerta))
            .inner_margin(egui::Margin::same(16.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.heading(
                        RichText::new("Aviso Importante: Uso em Jogos Online")
                            .color(cor_alerta)
                            .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if botao_acessivel(ui, "Ouvir Aviso").clicked() {
                            self.leitor.falar_interface(&format!(
                                "Aviso importante sobre uso em jogos online. {} {}",
                                texto_disclaimer_1, texto_disclaimer_2
                            ));
                        }
                    });
                });
                ui.add_space(8.0);

                let resp_1 = ui.add(
                    egui::Label::new(RichText::new(texto_disclaimer_1).color(Color32::WHITE))
                        .wrap()
                        .sense(sense_focavel()),
                );
                registrar_leitura_ui(ui, &resp_1, texto_disclaimer_1);

                ui.add_space(6.0);

                let resp_2 = ui.add(
                    egui::Label::new(
                        RichText::new(texto_disclaimer_2)
                            .color(COR_BRANCO)
                            .strong(),
                    )
                    .wrap()
                    .sense(sense_focavel()),
                );
                registrar_leitura_ui(ui, &resp_2, texto_disclaimer_2);
            });

        ui.add_space(12.0);

        // 2. Como usar e atalhos
        frame_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.heading(
                    RichText::new("Como Usar o GhostOverlay")
                        .color(Color32::WHITE)
                        .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if botao_acessivel(ui, "Ouvir Guia Completo").clicked() {
                        let texto_completo = format!(
                            "Aviso importante sobre jogos online. {} {} Como usar o GhostOverlay. {} Módulos disponíveis. {}",
                            texto_disclaimer_1,
                            texto_disclaimer_2,
                            itens_uso.join(" "),
                            itens_modulos.join(" ")
                        );
                        self.leitor.falar_interface(&texto_completo);
                    }
                });
            });
            ui.add_space(8.0);

            for (idx, item) in itens_uso.iter().enumerate() {
                if idx > 0 {
                    ui.add_space(4.0);
                }
                let label_resp = ui.add(
                    egui::Label::new(format!("• {}", item))
                        .wrap()
                        .sense(sense_focavel()),
                );
                registrar_leitura_ui(ui, &label_resp, item);
            }
        });

        ui.add_space(12.0);

        // 3. Resumo dos módulos
        frame_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(
                RichText::new("Módulos Disponíveis")
                    .color(COR_CIANO)
                    .strong(),
            );
            ui.add_space(8.0);

            for (idx, modulo) in itens_modulos.iter().enumerate() {
                if idx > 0 {
                    ui.add_space(4.0);
                }
                let label_resp = ui.add(
                    egui::Label::new(format!("• {}", modulo))
                        .wrap()
                        .sense(sense_focavel()),
                );
                registrar_leitura_ui(ui, &label_resp, *modulo);
            }
        });
    }

    pub(super) fn renderizar_aba_config(&mut self, ui: &mut Ui) {
        frame_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(
                RichText::new("Preferências Gerais")
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(8.0);

            ui.scope(|ui| {
                ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                let leitor_ui_resp = checkbox_acessivel(
                    ui,
                    &mut self.config.leitor_overlay_ativo,
                    "Leitor de tela da interface do overlay",
                );
                if leitor_ui_resp.changed() {
                    self.config.marcar_sujo();
                    if self.config.leitor_overlay_ativo {
                        enfileirar_fala_ui(
                            ui.ctx(),
                            "Leitor da interface do overlay ativado. Use Tab ou as setas para navegar.",
                        );
                    } else {
                        self.leitor.parar_leitura();
                    }
                }
            });
            texto_acessivel(
                ui,
                "Narra os botões, abas, interruptores e valores do próprio overlay ao navegar por teclado ou mouse.",
            );

            ui.add_space(10.0);

            ui.scope(|ui| {
                ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                if checkbox_acessivel(
                    ui,
                    &mut self.config.mostrar_logo_flutuante,
                    "Mostrar ícone flutuante ao minimizar",
                )
                .changed()
                {
                    self.config.marcar_sujo();
                }
            });
            let atalho_menu = self.config.atalhos.abrir_fechar_overlay.descricao();
            texto_acessivel(
                ui,
                &format!(
                    "Quando oculto, pressione {} para abrir o menu novamente.",
                    atalho_menu
                ),
            );

            ui.add_space(16.0);

            ui.horizontal(|ui| {
                let reset_resp = self.icones.botao_icone_texto(
                    ui,
                    Icone::Reset,
                    15.0,
                    COR_BRANCO,
                    "Restaurar Padrões",
                );
                registrar_leitura_ui(ui, &reset_resp, "Botão Restaurar Padrões");
                if reset_resp.clicked() {
                    self.confirmando_restaurar_padroes = true;
                }

                ui.add_space(12.0);

                let close_resp = self.icones.botao_icone_texto(
                    ui,
                    Icone::Fechar,
                    15.0,
                    COR_BRANCO,
                    "Fechar Aplicativo",
                );
                registrar_leitura_ui(ui, &close_resp, "Botão Fechar Aplicativo");
                if close_resp.clicked() {
                    self.deve_fechar = true;
                }
            });
        });

        ui.add_space(12.0);
        self.renderizar_card_atalhos(ui);

        ui.add_space(12.0);
        self.renderizar_card_compartilhar_perfis(ui);
    }

    pub(super) fn executar_restaurar_padroes(&mut self) {
        self.config.overlay_ativo = true;
        self.config.leitor_overlay_ativo = false;
        self.config.mostrar_logo_flutuante = true;

        self.perfis[self.perfil_atual].imagem = ConfigAjustesImagem::default();
        self.perfis[self.perfil_atual].daltonismo = ConfigFiltroDaltonismo::default();

        self.leitor.resetar_tudo();
        self.leitor.parar_leitura();
        self.lupa.ativo = false;
        self.mira = GerenciadorMira::default();
        self.conforto = GerenciadorConforto::default();

        self.restaurar_ordem_cards_perfil();
        self.aplicar_filtros_visuais();
        self.salvar_estado_no_perfil_atual();
        self.config.marcar_sujo();
        self.confirmando_restaurar_padroes = false;
    }

    fn renderizar_card_atalhos(&mut self, ui: &mut Ui) {
        frame_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.heading(
                    RichText::new("Atalhos de Teclado")
                        .color(Color32::WHITE)
                        .strong(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if botao_acessivel(ui, "Restaurar Atalhos").clicked() {
                        self.config.atalhos = ConfigAtalhos::default();
                        self.capturando_atalho = None;
                        self.config.marcar_sujo();
                        enfileirar_fala_ui(ui.ctx(), "Atalhos restaurados para o padrão.");
                    }
                });
            });
            ui.add_space(6.0);
            texto_acessivel(
                ui,
                "Personalize ou desative cada atalho global. Os atalhos funcionam mesmo com o menu minimizado dentro do jogo.",
            );
            ui.add_space(10.0);

            for (i, acao) in AcaoAtalho::TODAS.iter().copied().enumerate() {
                if i > 0 {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                }

                let gravando_esta = self.capturando_atalho == Some(acao);
                let mut habilitado = self.config.atalhos.obter(acao).habilitado;
                let texto_atalho = if gravando_esta {
                    "Pressione a tecla... (Esc cancela)".to_string()
                } else {
                    self.config.atalhos.obter(acao).descricao()
                };

                ui.horizontal(|ui| {
                    ui.scope(|ui| {
                        ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                        if checkbox_acessivel(ui, &mut habilitado, acao.titulo()).changed() {
                            self.config.atalhos.obter_mut(acao).habilitado = habilitado;
                            if !habilitado && gravando_esta {
                                self.capturando_atalho = None;
                            }
                            self.config.marcar_sujo();
                        }
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if botao_acessivel(ui, "Padrão").clicked() {
                            self.config.atalhos.restaurar_acao(acao);
                            if gravando_esta {
                                self.capturando_atalho = None;
                            }
                            self.config.marcar_sujo();
                        }

                        ui.add_space(6.0);

                        let botao_captura = egui::Button::new(
                            RichText::new(&texto_atalho)
                                .color(if gravando_esta {
                                    COR_CIANO
                                } else if habilitado {
                                    Color32::WHITE
                                } else {
                                    Color32::from_gray(150)
                                })
                                .strong(),
                        )
                        .fill(COR_FUNDO_INPUT)
                        .min_size(egui::vec2(170.0, 28.0));

                        let resp = ui.add_enabled(habilitado || gravando_esta, botao_captura);
                        let desc_falada = self.config.atalhos.obter(acao).descricao_falada();
                        registrar_leitura_ui(
                            ui,
                            &resp,
                            format!(
                                "Atalho para {}, {}. Pressione Enter para alterar.",
                                acao.titulo(),
                                desc_falada
                            ),
                        );

                        if resp.clicked() {
                            if gravando_esta {
                                self.capturando_atalho = None;
                            } else {
                                self.capturando_atalho = Some(acao);
                                enfileirar_fala_ui(
                                    ui.ctx(),
                                    format!(
                                        "Pressione a nova combinação de teclas para {}, ou Escape para cancelar.",
                                        acao.titulo()
                                    ),
                                );
                            }
                        }
                    });
                });

                texto_acessivel(ui, acao.descricao());

                if let Some(ref erro) = self.erros_registro_atalhos[acao.indice()] {
                    ui.add_space(4.0);
                    let err_resp = ui.label(RichText::new(erro).color(COR_PERIGO));
                    registrar_leitura_ui(ui, &err_resp, erro);
                }
            }
        });
    }

    fn renderizar_card_compartilhar_perfis(&mut self, ui: &mut Ui) {
        let state_id = Id::new("ghost_overlay_transferencia_perfil");
        let dialog_slot_id = Id::new("ghost_overlay_dialogo_arquivo_slot");

        let mut estado = ui
            .ctx()
            .data(|d| d.get_temp::<EstadoTransferenciaPerfil>(state_id))
            .unwrap_or_default();

        let dialog_slot = ui.ctx().data_mut(|d| {
            d.get_temp::<Arc<Mutex<Option<ResultadoDialogoArquivo>>>>(dialog_slot_id)
                .unwrap_or_else(|| {
                    let arc = Arc::new(Mutex::new(None));
                    d.insert_temp(dialog_slot_id, Arc::clone(&arc));
                    arc
                })
        });

        if let Some(resultado) = dialog_slot.lock().unwrap().take() {
            estado.dialogo_aberto = false;
            match resultado {
                ResultadoDialogoArquivo::SalvarConcluido(Ok(msg)) => {
                    estado.mensagem_status = Some((msg.clone(), false));
                    enfileirar_fala_ui(ui.ctx(), msg);
                }
                ResultadoDialogoArquivo::SalvarConcluido(Err(err)) => {
                    estado.mensagem_status = Some((err.clone(), true));
                    enfileirar_fala_ui(ui.ctx(), err);
                }
                ResultadoDialogoArquivo::AbrirConcluido(Ok(perfil)) => {
                    let nome_importado = self.importar_perfil(perfil);
                    estado.perfil_exportar_idx = Some(self.perfil_atual);
                    let msg = format!("Perfil \"{}\" importado e ativado!", nome_importado);
                    estado.mensagem_status = Some((msg.clone(), false));
                    enfileirar_fala_ui(ui.ctx(), msg);
                }
                ResultadoDialogoArquivo::AbrirConcluido(Err(err)) => {
                    estado.mensagem_status = Some((err.clone(), true));
                    enfileirar_fala_ui(ui.ctx(), err);
                }
                ResultadoDialogoArquivo::Cancelado => {}
            }
        }

        let max_idx = self.perfis.len().saturating_sub(1);
        let mut idx_exportar = estado
            .perfil_exportar_idx
            .unwrap_or(self.perfil_atual)
            .min(max_idx);

        frame_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(
                RichText::new("Exportar e Importar Perfis")
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(6.0);
            texto_acessivel(
                ui,
                "Salve um perfil em arquivo (.json), gere um código para usar em outro computador ou compartilhar com outro jogador.",
            );

            ui.add_space(10.0);
            ui.label(
                RichText::new("Exportar perfil")
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.label("Perfil selecionado");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let selected_name = self
                        .perfis
                        .get(idx_exportar)
                        .map(|p| p.nome.as_str())
                        .unwrap_or("Perfil");

                    let combo_resp = egui::ComboBox::from_id_salt("cb_exportar_perfil_select")
                        .selected_text(selected_name)
                        .show_ui(ui, |ui| {
                            for (i, p) in self.perfis.iter().enumerate() {
                                if opcao_selecionavel_acessivel(ui, &mut idx_exportar, i, &p.nome)
                                    .changed()
                                {
                                    estado.perfil_exportar_idx = Some(idx_exportar);
                                    estado.codigo_gerado.clear();
                                }
                            }
                        });
                    registrar_leitura_ui(
                        ui,
                        &combo_resp.response,
                        format!("Perfil para exportar, {}", selected_name),
                    );
                });
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if botao_acessivel(ui, "Exportar Arquivo (.json)").clicked()
                    && !estado.dialogo_aberto
                {
                    self.salvar_estado_no_perfil_atual();
                    if let Some(perfil_snapshot) = self.perfis.get(idx_exportar).cloned() {
                        match perfil_snapshot.exportar_para_json() {
                            Ok(json_conteudo) => {
                                estado.dialogo_aberto = true;
                                let slot_clone = Arc::clone(&dialog_slot);
                                let ctx_clone = ui.ctx().clone();
                                let nome_perfil = perfil_snapshot.nome.clone();

                                std::thread::spawn(move || {
                                    let resultado = match selecionar_caminho_salvar_perfil(
                                        &nome_perfil,
                                    ) {
                                        Some(caminho) => match std::fs::write(&caminho, json_conteudo)
                                        {
                                            Ok(()) => ResultadoDialogoArquivo::SalvarConcluido(
                                                Ok(format!(
                                                    "Perfil \"{}\" salvo em {}.",
                                                    nome_perfil,
                                                    caminho.display()
                                                )),
                                            ),
                                            Err(e) => ResultadoDialogoArquivo::SalvarConcluido(
                                                Err(format!("Erro ao salvar arquivo: {}", e)),
                                            ),
                                        },
                                        None => ResultadoDialogoArquivo::Cancelado,
                                    };
                                    *slot_clone.lock().unwrap() = Some(resultado);
                                    ctx_clone.request_repaint();
                                });
                            }
                            Err(err) => {
                                estado.mensagem_status = Some((err.clone(), true));
                                enfileirar_fala_ui(ui.ctx(), err);
                            }
                        }
                    }
                }

                if botao_acessivel(ui, "Gerar Código e Copiar").clicked() {
                    self.salvar_estado_no_perfil_atual();
                    if let Some(perfil_snapshot) = self.perfis.get(idx_exportar).cloned() {
                        match perfil_snapshot.exportar_para_codigo() {
                            Ok(codigo) => {
                                estado.codigo_gerado = codigo.clone();
                                ui.ctx().copy_text(codigo.clone());
                                let copiou = escrever_texto_area_transferencia(&codigo);
                                let msg = if copiou {
                                    format!(
                                        "Código do perfil \"{}\" gerado e copiado para a área de transferência!",
                                        perfil_snapshot.nome
                                    )
                                } else {
                                    format!(
                                        "Código do perfil \"{}\" gerado abaixo (não foi possível acessar a área de transferência).",
                                        perfil_snapshot.nome
                                    )
                                };
                                estado.mensagem_status = Some((msg.clone(), !copiou));
                                enfileirar_fala_ui(ui.ctx(), msg);
                            }
                            Err(err) => {
                                estado.mensagem_status = Some((err.clone(), true));
                                enfileirar_fala_ui(ui.ctx(), err);
                            }
                        }
                    }
                }
            });

            if !estado.codigo_gerado.is_empty() {
                ui.add_space(6.0);
                let mut preview = estado.codigo_gerado.clone();
                let out_edit = ui.add(
                    egui::TextEdit::singleline(&mut preview)
                        .desired_width(ui.available_width())
                        .font(egui::TextStyle::Monospace),
                );
                registrar_leitura_ui(
                    ui,
                    &out_edit,
                    "Código de perfil gerado, já copiado para a área de transferência",
                );
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);

            ui.label(
                RichText::new("Importar perfil")
                    .color(Color32::WHITE)
                    .strong(),
            );
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                if botao_acessivel(ui, "Importar Arquivo (.json)").clicked()
                    && !estado.dialogo_aberto
                {
                    estado.dialogo_aberto = true;
                    let slot_clone = Arc::clone(&dialog_slot);
                    let ctx_clone = ui.ctx().clone();

                    std::thread::spawn(move || {
                        let resultado = match selecionar_caminho_abrir_perfil() {
                            Some(caminho) => match std::fs::read_to_string(&caminho) {
                                Ok(conteudo) => ResultadoDialogoArquivo::AbrirConcluido(
                                    PerfilJogo::importar_de_texto(&conteudo),
                                ),
                                Err(e) => ResultadoDialogoArquivo::AbrirConcluido(Err(format!(
                                    "Erro ao ler arquivo: {}",
                                    e
                                ))),
                            },
                            None => ResultadoDialogoArquivo::Cancelado,
                        };
                        *slot_clone.lock().unwrap() = Some(resultado);
                        ctx_clone.request_repaint();
                    });
                }

                if botao_acessivel(ui, "Colar da Área de Transferência").clicked() {
                    if let Some(texto_clip) = ler_texto_area_transferencia() {
                        estado.codigo_importar = texto_clip.trim().to_string();
                        let msg = "Texto colado no campo de importação.";
                        estado.mensagem_status = Some((msg.to_string(), false));
                        enfileirar_fala_ui(ui.ctx(), msg);
                    } else {
                        let msg = "Nenhum texto encontrado na área de transferência.";
                        estado.mensagem_status = Some((msg.to_string(), true));
                        enfileirar_fala_ui(ui.ctx(), msg);
                    }
                }
            });

            ui.add_space(6.0);
            let input_edit = ui.add(
                egui::TextEdit::singleline(&mut estado.codigo_importar)
                    .hint_text("Cole aqui o código GHOST1:... ou JSON do perfil")
                    .desired_width(ui.available_width())
                    .font(egui::TextStyle::Monospace),
            );
            registrar_leitura_ui(
                ui,
                &input_edit,
                "Campo de texto para colar código ou JSON de perfil",
            );

            let enter_no_campo =
                input_edit.has_focus() && ui.input(|i| i.key_pressed(Key::Enter));

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if botao_acessivel(ui, "Importar Código").clicked() || enter_no_campo {
                    match PerfilJogo::importar_de_texto(&estado.codigo_importar) {
                        Ok(perfil) => {
                            let nome_importado = self.importar_perfil(perfil);
                            estado.perfil_exportar_idx = Some(self.perfil_atual);
                            estado.codigo_importar.clear();
                            let msg =
                                format!("Perfil \"{}\" importado e ativado!", nome_importado);
                            estado.mensagem_status = Some((msg.clone(), false));
                            enfileirar_fala_ui(ui.ctx(), msg);
                        }
                        Err(err) => {
                            estado.mensagem_status = Some((err.clone(), true));
                            enfileirar_fala_ui(ui.ctx(), err);
                        }
                    }
                }

                if !estado.codigo_importar.is_empty() && botao_acessivel(ui, "Limpar").clicked() {
                    estado.codigo_importar.clear();
                    estado.mensagem_status = None;
                }
            });

            if let Some((ref msg, is_error)) = estado.mensagem_status {
                ui.add_space(8.0);
                let cor_texto = if is_error { COR_PERIGO } else { COR_CIANO };
                egui::Frame::none()
                    .fill(COR_FUNDO_INPUT)
                    .rounding(4.0)
                    .inner_margin(egui::Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let status_resp = ui.add(
                            egui::Label::new(RichText::new(msg).color(cor_texto))
                                .wrap()
                                .sense(sense_focavel()),
                        );
                        registrar_leitura_ui(ui, &status_resp, msg);
                    });
            }
        });

        ui.ctx()
            .data_mut(|d| d.insert_temp(state_id, estado));
    }
}