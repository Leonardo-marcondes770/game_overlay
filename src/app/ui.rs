// src/app/ui.rs
use egui::{
    Align, Align2, Color32, Context, CursorIcon, Frame, Layout, Margin, Order, Rect, RichText,
    Rounding, Stroke, Ui, Vec2,
};
use crate::app::tema::{
    botao_reset_card, cabecalho_card_com_reset, frame_card, frame_janela, slider_com_caixa,
    COR_CIANO, COR_DESTAQUE_AZUL, COR_FUNDO_JANELA, COR_FUNDO_SIDEBAR, COR_PERIGO,
};
use crate::app::{AbaMenu, GhostOverlayApp};
use crate::config::AppConfig;
use crate::filtros::{self, ModoDaltonismo};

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

impl GhostOverlayApp {
    pub(super) fn renderizar_logo_flutuante(&mut self, ctx: &Context) {
        let monitor = rect_monitor_principal(ctx);
        let diametro = 54.0;

        let mut pos = self
            .pos_logo_flutuante
            .unwrap_or_else(|| egui::pos2(monitor.min.x + 24.0, monitor.min.y + 24.0));

        egui::Area::new(egui::Id::new("ghost_logo_flutuante"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(
                    Vec2::splat(diametro),
                    egui::Sense::click_and_drag(),
                );

                if resp.dragged() {
                    pos += resp.drag_delta();
                    pos.x = pos.x.clamp(monitor.min.x, monitor.max.x - diametro);
                    pos.y = pos.y.clamp(monitor.min.y, monitor.max.y - diametro);
                    self.pos_logo_flutuante = Some(pos);
                } else if self.pos_logo_flutuante.is_none() {
                    self.pos_logo_flutuante = Some(pos);
                }

                let cor_borda = if resp.hovered() || resp.dragged() {
                    COR_DESTAQUE_AZUL
                } else {
                    COR_CIANO
                };

                let centro = rect.center();
                let raio = diametro * 0.5 - 1.0;

                ui.painter()
                    .circle_filled(centro, raio, COR_FUNDO_SIDEBAR);
                ui.painter()
                    .circle_stroke(centro, raio, Stroke::new(2.0, cor_borda));

                if let Some(tex) = &self.logo_texture {
                    let img_rect = Rect::from_center_size(centro, Vec2::splat(34.0));
                    egui::Image::new(tex).paint_at(ui, img_rect);
                } else {
                    ui.painter().text(
                        centro,
                        Align2::CENTER_CENTER,
                        "👻",
                        egui::FontId::proportional(26.0),
                        Color32::WHITE,
                    );
                }

                if resp.clicked() {
                    self.modo_menu_interativo = true;
                }

                if resp.secondary_clicked() {
                    self.config.mostrar_logo_flutuante = false;
                }

                resp.on_hover_text(
                    "GhostOverlay\n• Clique esquerdo: Abrir menu\n• Arraste: Mover logo\n• Clique direito: Esconder logo",
                );
            });
    }

    pub(super) fn renderizar_janela_principal(&mut self, ctx: &Context) {
        let monitor = rect_monitor_principal(ctx);
        let largura_inicial = (monitor.width() * 0.80).clamp(1040.0, 1280.0);
        let altura_inicial = (monitor.height() * 0.80).clamp(640.0, 780.0);
        let pos_inicial = egui::pos2(
            monitor.center().x - largura_inicial * 0.5,
            monitor.center().y - altura_inicial * 0.5,
        );

        let resp = egui::Window::new("GhostOverlay_Principal")
            .title_bar(false)
            .resizable(true)
            .collapsible(false)
            .movable(true)
            .frame(frame_janela())
            .default_pos(pos_inicial)
            .default_size(Vec2::new(largura_inicial, altura_inicial))
            .min_size(Vec2::new(640.0, 460.0))
            .show(ctx, |ui| {
                let total_rect = ui.available_rect_before_wrap();
                ui.expand_to_include_rect(total_rect);

                let sidebar_width = 185.0;
                let sidebar_rect = Rect::from_min_size(
                    total_rect.min,
                    egui::vec2(sidebar_width, total_rect.height()),
                );
                let content_rect = Rect::from_min_max(
                    egui::pos2(total_rect.min.x + sidebar_width, total_rect.min.y),
                    total_rect.max,
                );

                self.renderizar_barra_lateral(ui, sidebar_rect);
                self.renderizar_area_conteudo(ui, ctx, content_rect);
            });

        let main_win_rect = resp.as_ref().map(|r| r.response.rect);

        // Troca o ponteiro do mouse dentro da margem opaca de 10px das bordas/cantos da janela
        if !self.confirmando_exclusao_perfil {
            if let Some(win_rect) = main_win_rect {
                if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
                    let sobre_botoes_topo =
                        pos.y <= win_rect.min.y + 42.0 && pos.x >= win_rect.max.x - 95.0;

                    if win_rect.contains(pos) && !sobre_botoes_topo {
                        let margem = 10.0;
                        let na_esquerda = (pos.x - win_rect.min.x) <= margem;
                        let na_direita = (win_rect.max.x - pos.x) <= margem;
                        let no_topo = (pos.y - win_rect.min.y) <= margem;
                        let na_base = (win_rect.max.y - pos.y) <= margem;

                        let cursor = match (na_esquerda, na_direita, no_topo, na_base) {
                            (true, _, true, _) | (_, true, _, true) => {
                                Some(CursorIcon::ResizeNwSe)
                            }
                            (_, true, true, _) | (true, _, _, true) => {
                                Some(CursorIcon::ResizeNeSw)
                            }
                            (true, _, _, _) | (_, true, _, _) => {
                                Some(CursorIcon::ResizeHorizontal)
                            }
                            (_, _, true, _) | (_, _, _, true) => {
                                Some(CursorIcon::ResizeVertical)
                            }
                            _ => None,
                        };

                        if let Some(icon) = cursor {
                            ctx.set_cursor_icon(icon);
                        }
                    }
                }
            }
        }

        if self.confirmando_exclusao_perfil {
            self.renderizar_popup_excluir_perfil(ctx, main_win_rect, monitor.center());
        }
    }

    fn renderizar_popup_excluir_perfil(
        &mut self,
        ctx: &Context,
        main_win_rect: Option<Rect>,
        centro_tela: egui::Pos2,
    ) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.confirmando_exclusao_perfil = false;
            return;
        }

        if let Some(rect) = main_win_rect {
            egui::Area::new(egui::Id::new("backdrop_excluir_perfil"))
                .order(Order::Middle)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    let (resp, painter) =
                        ui.allocate_painter(rect.size(), egui::Sense::click());
                    painter.rect_filled(
                        rect,
                        Rounding::same(8.0),
                        Color32::from_black_alpha(150),
                    );
                    if resp.clicked() {
                        self.confirmando_exclusao_perfil = false;
                    }
                });
        }

        let nome_perfil = self
            .perfis
            .get(self.perfil_atual)
            .map(|p| p.nome.clone())
            .unwrap_or_else(|| "Perfil".to_string());

        let frame_popup = Frame::none()
            .fill(COR_FUNDO_SIDEBAR)
            .rounding(8.0)
            .stroke(Stroke::new(1.5, COR_CIANO))
            .inner_margin(Margin::same(20.0));

        egui::Window::new("Popup_Excluir_Perfil")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .movable(false)
            .auto_sized()
            .order(Order::Foreground)
            .pivot(Align2::CENTER_CENTER)
            .fixed_pos(centro_tela)
            .frame(frame_popup)
            .show(ctx, |ui| {
                ui.heading(
                    RichText::new("Excluir Perfil")
                        .color(COR_CIANO)
                        .strong(),
                );
                ui.add_space(8.0);

                ui.label(format!("Deseja excluir \"{}\"?", nome_perfil));
                ui.add_space(16.0);

                ui.horizontal(|ui| {
                    let btn_excluir = egui::Button::new(
                        RichText::new("Excluir")
                            .color(Color32::WHITE)
                            .strong(),
                    )
                    .fill(COR_PERIGO)
                    .min_size(Vec2::new(105.0, 32.0));

                    if ui.add(btn_excluir).clicked() {
                        self.excluir_perfil_atual();
                    }

                    ui.add_space(12.0);

                    let btn_cancelar = egui::Button::new(
                        RichText::new("Cancelar")
                            .color(Color32::WHITE)
                            .strong(),
                    )
                    .fill(COR_DESTAQUE_AZUL)
                    .min_size(Vec2::new(105.0, 32.0));

                    if ui.add(btn_cancelar).clicked() {
                        self.confirmando_exclusao_perfil = false;
                    }
                });
            });
    }

    fn renderizar_barra_lateral(&mut self, ui: &mut Ui, sidebar_rect: Rect) {
        ui.painter().rect_filled(
            sidebar_rect,
            Rounding {
                nw: 6.0,
                sw: 6.0,
                ne: 0.0,
                se: 0.0,
            },
            COR_FUNDO_SIDEBAR,
        );

        let sidebar_inner = sidebar_rect.shrink(14.0);
        let mut sidebar_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(sidebar_inner)
                .layout(Layout::top_down(Align::Min)),
        );

        sidebar_ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            if let Some(tex) = &self.logo_texture {
                ui.add(egui::Image::new(tex).max_size(Vec2::splat(60.0)));
            } else {
                ui.label(RichText::new("👻").size(50.0));
            }
            ui.add_space(4.0);
            ui.heading(
                RichText::new("Perfis de jogos")
                    .color(COR_CIANO)
                    .strong(),
            );
        });

        sidebar_ui.add_space(16.0);

        let altura_rodape = 84.0;
        let altura_lista = (sidebar_ui.available_height() - altura_rodape).max(120.0);

        egui::ScrollArea::vertical()
            .id_salt("scroll_lista_perfis")
            .max_height(altura_lista)
            .show(&mut sidebar_ui, |ui| {
                let qtd = self.perfis.len();
                for idx in 0..qtd {
                    let selecionado =
                        self.aba_atual == AbaMenu::Perfis && self.perfil_atual == idx;
                    let nao_utilizado = !self.perfis[idx].utilizado;

                    let resp = ui.add_sized(
                        [ui.available_width(), 32.0],
                        egui::Button::new(&self.perfis[idx].nome).selected(selecionado),
                    );

                    // Pip ciano indicando perfil ainda não utilizado
                    if nao_utilizado {
                        let centro_pip =
                            egui::pos2(resp.rect.min.x + 12.0, resp.rect.center().y);
                        ui.painter().circle_filled(
                            centro_pip,
                            6.5,
                            Color32::from_rgba_unmultiplied(0, 197, 175, 45),
                        );
                        ui.painter().circle_filled(centro_pip, 4.0, COR_CIANO);
                    }

                    if resp.clicked() {
                        self.aba_atual = AbaMenu::Perfis;
                        self.trocar_perfil(idx);
                    }
                }

                ui.add_space(6.0);
                ui.scope(|ui| {
                    let widgets = &mut ui.visuals_mut().widgets;

                    widgets.inactive.bg_fill = COR_FUNDO_JANELA;
                    widgets.inactive.weak_bg_fill = COR_FUNDO_JANELA;
                    widgets.inactive.fg_stroke = Stroke::new(1.5, COR_CIANO);

                    widgets.hovered.fg_stroke = Stroke::new(2.0, Color32::WHITE);
                    widgets.active.fg_stroke = Stroke::new(2.0, Color32::WHITE);

                    if ui
                        .add_sized(
                            [ui.available_width(), 32.0],
                            egui::Button::new("+ Novo Perfil"),
                        )
                        .clicked()
                    {
                        self.adicionar_novo_perfil();
                    }
                });
            });

        sidebar_ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(4.0);
            if ui
                .add_sized(
                    [sidebar_inner.width(), 32.0],
                    egui::SelectableLabel::new(
                        self.aba_atual == AbaMenu::Config,
                        "⚙ Configurações",
                    ),
                )
                .clicked()
            {
                self.aba_atual = AbaMenu::Config;
                self.confirmando_exclusao_perfil = false;
            }
            if ui
                .add_sized(
                    [sidebar_inner.width(), 32.0],
                    egui::SelectableLabel::new(self.aba_atual == AbaMenu::Guia, "📖 Guia"),
                )
                .clicked()
            {
                self.aba_atual = AbaMenu::Guia;
                self.confirmando_exclusao_perfil = false;
            }
        });
    }

    fn renderizar_area_conteudo(&mut self, ui: &mut Ui, ctx: &Context, content_rect: Rect) {
        let content_inner = Rect::from_min_max(
            egui::pos2(content_rect.min.x + 18.0, content_rect.min.y + 12.0),
            egui::pos2(content_rect.max.x - 14.0, content_rect.max.y - 12.0),
        );
        let mut content_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content_inner)
                .layout(Layout::top_down(Align::Min)),
        );

        self.renderizar_cabecalho(&mut content_ui);
        content_ui.add_space(10.0);

        egui::ScrollArea::vertical()
            .id_salt("scroll_conteudo_geral")
            .auto_shrink([false, false])
            .show(&mut content_ui, |ui| {
                Frame::none()
                    .inner_margin(Margin {
                        left: 0.0,
                        right: 18.0,
                        top: 0.0,
                        bottom: 12.0,
                    })
                    .show(ui, |ui| match self.aba_atual {
                        AbaMenu::Perfis => self.renderizar_aba_perfis(ui, ctx),
                        AbaMenu::Guia => self.renderizar_aba_guia(ui),
                        AbaMenu::Config => self.renderizar_aba_config(ui),
                    });
            });
    }

    fn renderizar_cabecalho(&mut self, ui: &mut Ui) {
        Frame::none()
            .inner_margin(Margin {
                left: 0.0,
                right: 14.0,
                top: 0.0,
                bottom: 0.0,
            })
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    match self.aba_atual {
                        AbaMenu::Perfis => {
                            if self.editando_nome_perfil {
                                if let Some(perfil) = self.perfis.get_mut(self.perfil_atual) {
                                    let edit = ui.add(
                                        egui::TextEdit::singleline(&mut perfil.nome)
                                            .desired_width(210.0),
                                    );
                                    edit.request_focus();

                                    if ui.button("✔").clicked()
                                        || ui.input(|i| i.key_pressed(egui::Key::Enter))
                                    {
                                        if perfil.nome.trim().is_empty() {
                                            perfil.nome =
                                                format!("Perfil {}", self.perfil_atual + 1);
                                        }
                                        self.editando_nome_perfil = false;
                                    }
                                }
                            } else {
                                let nome_atual = self
                                    .perfis
                                    .get(self.perfil_atual)
                                    .map(|p| p.nome.clone())
                                    .unwrap_or_else(|| "Perfil".to_string());

                                ui.heading(
                                    RichText::new(nome_atual).color(COR_CIANO).strong(),
                                );

                                if ui
                                    .small_button("✏")
                                    .on_hover_text("Renomear perfil")
                                    .clicked()
                                {
                                    self.editando_nome_perfil = true;
                                }

                                if self.perfis.len() > 1
                                    && ui
                                        .small_button("🗑")
                                        .on_hover_text("Excluir perfil atual")
                                        .clicked()
                                {
                                    self.confirmando_exclusao_perfil = true;
                                }
                            }
                        }
                        AbaMenu::Guia => {
                            ui.heading(
                                RichText::new("Guia de Uso").color(COR_CIANO).strong(),
                            );
                        }
                        AbaMenu::Config => {
                            ui.heading(
                                RichText::new("Configurações").color(COR_CIANO).strong(),
                            );
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("❌").on_hover_text("Fechar Overlay").clicked() {
                            self.deve_fechar = true;
                        }
                        if ui
                            .button("—")
                            .on_hover_text("Minimizar Menu (Shift+F11 para alternar)")
                            .clicked()
                        {
                            self.modo_menu_interativo = false;
                        }
                    });
                });
            });
    }

    fn renderizar_aba_perfis(&mut self, ui: &mut Ui, ctx: &Context) {
        let espaco_colunas = 16.0;
        let largura_total = ui.available_width().max(260.0);
        let mut mudou_video = false;

        if largura_total >= 760.0 {
            let largura_coluna = ((largura_total - espaco_colunas) / 2.0).floor();

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = espaco_colunas;

                ui.vertical(|ui| {
                    ui.set_width(largura_coluna);
                    self.desenhar_cards_esquerda(ui, &mut mudou_video);
                });

                ui.vertical(|ui| {
                    ui.set_width(largura_coluna);
                    self.desenhar_cards_direita(ui, ctx);
                });
            });
        } else {
            self.desenhar_cards_esquerda(ui, &mut mudou_video);
            ui.add_space(12.0);
            self.desenhar_cards_direita(ui, ctx);
        }

        if mudou_video {
            filtros::atualizar_filtros(
                self.config.filtro_atual,
                self.config.brilho,
                self.config.contraste,
                self.config.saturacao,
                self.config.intensidade,
            );
            self.salvar_estado_no_perfil_atual();
        }
    }

    fn desenhar_cards_esquerda(&mut self, ui: &mut Ui, mudou_video: &mut bool) {
        let card = frame_card();
        let padrao = AppConfig::default();

        // Card 1: Ajustes de Imagem
        card.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if cabecalho_card_com_reset(
                ui,
                "Ajustes de Imagem",
                "Restaurar contraste, saturação e brilho",
            ) {
                self.config.contraste = padrao.contraste;
                self.config.saturacao = padrao.saturacao;
                self.config.brilho = padrao.brilho;
                *mudou_video = true;
            }
            ui.add_space(8.0);

            ui.label("Contraste");
            *mudou_video |= slider_com_caixa(ui, &mut self.config.contraste, 0.3..=2.0, "", 2);

            ui.add_space(6.0);
            ui.label("Saturação");
            *mudou_video |= slider_com_caixa(ui, &mut self.config.saturacao, 0.0..=3.0, "", 2);

            ui.add_space(6.0);
            ui.label("Brilho");
            *mudou_video |= slider_com_caixa(ui, &mut self.config.brilho, -0.5..=0.5, "", 2);
        });

        ui.add_space(12.0);

        // Card 2: Filtro de Daltonismo
        card.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if cabecalho_card_com_reset(ui, "Filtro", "Restaurar filtro de daltonismo") {
                self.config.filtro_atual = padrao.filtro_atual;
                self.config.intensidade = padrao.intensidade;
                *mudou_video = true;
            }
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label("Modo");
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
        });

        ui.add_space(12.0);

        // Card 3: Limitador de Áudio
        card.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if cabecalho_card_com_reset(
                ui,
                "Limitador de Áudio",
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
                        ui.visuals_mut().selection.bg_fill = COR_CIANO;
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
            ui.label("Teto de Volume");
            let mut limite_pct = self.config.limite_volume * 100.0;
            if slider_com_caixa(ui, &mut limite_pct, 5.0..=95.0, "%", 0) {
                self.config.limite_volume = limite_pct / 100.0;
                self.audio.set_limite(self.config.limite_volume);
                self.salvar_estado_no_perfil_atual();
            }
        });

        ui.add_space(12.0);

        // Card 4: Mira Auxiliar
        card.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.mira.exibir_ui(ui) {
                self.salvar_estado_no_perfil_atual();
            }
        });
    }

    fn desenhar_cards_direita(&mut self, ui: &mut Ui, ctx: &Context) {
        let card = frame_card();
        let padrao = AppConfig::default();

        // Card 4: Lupa
        card.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if botao_reset_card(ui, "Restaurar configurações da lupa") {
                    self.lupa.ativo = padrao.lupa_ativa;
                    self.lupa.modo_mouse = padrao.lupa_modo_mouse;
                    self.lupa.fator_zoom = padrao.lupa_fator_zoom;
                    self.lupa.tamanho_janela = padrao.lupa_tamanho_janela;
                    self.lupa.pixel_art = padrao.lupa_pixel_art;
                    self.salvar_estado_no_perfil_atual();
                }
            });

            if self.lupa.exibir_ui(ui) {
                self.modo_menu_interativo = false;
            }
        });

        ui.add_space(12.0);

        // Card 5: Leitor de Tela (OCR)
        card.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                if botao_reset_card(ui, "Restaurar leitor de tela e voz") {
                    self.leitor.ativo = padrao.leitor_ativo;
                    self.leitor.tts_volume = padrao.tts_volume;
                    self.leitor.tts_velocidade = padrao.tts_velocidade;
                    self.leitor.tts_pitch = padrao.tts_pitch;
                    self.leitor.leitura_periodica = padrao.leitura_periodica;
                    self.leitor.intervalo_leitura = padrao.intervalo_leitura;
                    self.leitor.leitura_mouse = padrao.leitura_mouse;
                    self.leitor.largura_area_mouse = padrao.largura_area_mouse;
                    self.leitor.altura_area_mouse = padrao.altura_area_mouse;
                    self.leitor.regiao_selecionada = None;
                    self.leitor.texto_extraido =
                        String::from("Nenhum texto processado ainda.");
                    self.leitor.atualizar_config_tts();
                    self.salvar_estado_no_perfil_atual();
                }
            });

            if self.leitor.exibir_ui(ui, ctx) {
                self.modo_menu_interativo = false;
            }
        });

        ui.add_space(12.0);

        // Card 6: Conforto Visual (Cinetose)
        card.show(ui, |ui| {
            ui.set_width(ui.available_width());
            if self.conforto.exibir_ui(ui) {
                self.salvar_estado_no_perfil_atual();
            }
        });
    }

    fn renderizar_aba_guia(&self, ui: &mut Ui) {
        frame_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(RichText::new("Atalhos e Controles").strong());
            ui.add_space(8.0);
            ui.label("• Shift + F11: Oculta ou exibe este menu sobre o jogo.");
            ui.label(
                "• Logo Flutuante: Ao minimizar, arraste a logo pela tela, clique esquerdo para abrir o menu ou clique direito para escondê-la.",
            );
            ui.label(
                "• Perfis Dinâmicos: Clique em '+ Novo Perfil' para criar presets, '✏' para renomear ou '🗑' para excluir. Perfis com ponto ciano ainda não foram utilizados.",
            );
            ui.label(
                "• Reset por Card (↺): Restaura os padrões apenas daquele módulo.",
            );
            ui.label(
                "• Sliders: Arraste a barra ou clique no número ao lado para digitar um valor exato.",
            );
            ui.label(
                "• Bordas da Janela: Arraste qualquer canto ou borda para redimensionar o painel.",
            );
        });
    }

    fn renderizar_aba_config(&mut self, ui: &mut Ui) {
        frame_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.heading(RichText::new("Gerenciamento do Software").strong());
            ui.add_space(8.0);

            ui.scope(|ui| {
                ui.visuals_mut().selection.bg_fill = COR_CIANO;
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
                if ui.button("Resetar Tudo").clicked() {
                    self.config = AppConfig::default();
                    filtros::atualizar_filtros(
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
                    self.mira = crate::crosshair::GerenciadorMira::default();
                    self.conforto = crate::viewComfort::GerenciadorConforto::default();
                    self.salvar_estado_no_perfil_atual();
                }

                ui.add_space(12.0);

                if ui.button("🛑 Fechar Software").clicked() {
                    self.deve_fechar = true;
                }
            });
        });
    }
}