//! Real-time screen magnifier supporting cursor tracking and fixed screen regions.

use std::sync::mpsc::{sync_channel, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use egui::{
    Align2, Color32, ColorImage, Context, CursorIcon, FontId, Id, Order, Pos2, Rect, Sense,
    Stroke, TextureHandle, TextureOptions, Ui, Vec2,
};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetSystemMetrics, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

use crate::app::icons::BancoIcones;
use crate::app::theme::{
    botao_acessivel, cabecalho_card_com_toggle, checkbox_acessivel, opcao_selecionavel_acessivel,
    registrar_leitura_ui, rotulo_controle, secao_avancada_acessivel, slider_com_caixa, COR_BRANCO,
};
use crate::system::screen_capture::capturar_regiao_bgra;

#[derive(Clone)]
struct MagnifierSyncState {
    active: bool,
    follow_cursor: bool,
    global_center_x: i32,
    global_center_y: i32,
    source_width: u32,
    source_height: u32,
    capture_fps: u64,
}

pub struct GerenciadorLupa {
    pub ativo: bool,
    pub modo_mouse: bool,
    pub fator_zoom: f32,
    pub tamanho_janela: f32,
    pub pixel_art: bool,
    pub fps_captura: u64,

    pub selecionando_centro: bool,
    pub area_fixa: Option<Rect>,
    pub ponto_inicial: Option<Pos2>,

    texture: Option<TextureHandle>,
    rx_image: Receiver<ColorImage>,
    sync_state: Arc<Mutex<MagnifierSyncState>>,
}

impl GerenciadorLupa {
    pub fn new(ctx: Context) -> Self {
        let (tx, rx) = sync_channel::<ColorImage>(1);

        let sync_state = Arc::new(Mutex::new(MagnifierSyncState {
            active: false,
            follow_cursor: true,
            global_center_x: 0,
            global_center_y: 0,
            source_width: 100,
            source_height: 100,
            capture_fps: 24,
        }));

        let thread_state = Arc::clone(&sync_state);
        let thread_ctx = ctx.clone();

        thread::spawn(move || {
            loop {
                let frame_start = Instant::now();
                let state = thread_state.lock().unwrap().clone();

                if state.active {
                    let mut center_x = state.global_center_x;
                    let mut center_y = state.global_center_y;

                    if state.follow_cursor {
                        let mut pt = POINT { x: 0, y: 0 };
                        unsafe {
                            GetCursorPos(&mut pt);
                        }
                        center_x = pt.x;
                        center_y = pt.y;
                    }

                    if let Some(color_img) = Self::capture_region(
                        center_x,
                        center_y,
                        state.source_width,
                        state.source_height,
                    ) {
                        if tx.try_send(color_img).is_ok() {
                            thread_ctx.request_repaint();
                        }
                    }

                    let elapsed = frame_start.elapsed();
                    let target_delay = Duration::from_millis(1000 / state.capture_fps.max(1));
                    if target_delay > elapsed {
                        thread::sleep(target_delay - elapsed);
                    }
                } else {
                    thread::sleep(Duration::from_millis(200));
                }
            }
        });

        Self {
            ativo: false,
            modo_mouse: true,
            fator_zoom: 3.0,
            tamanho_janela: 300.0,
            pixel_art: false,
            fps_captura: 24,
            selecionando_centro: false,
            area_fixa: None,
            ponto_inicial: None,
            texture: None,
            rx_image: rx,
            sync_state,
        }
    }

    fn capture_region(center_x: i32, center_y: i32, width: u32, height: u32) -> Option<ColorImage> {
        let left = center_x - (width as i32 / 2);
        let top = center_y - (height as i32 / 2);
        let captura = capturar_regiao_bgra(left, top, width, height)?;

        let mut pixels = Vec::with_capacity((captura.width * captura.height) as usize);
        for chunk in captura.pixels.chunks_exact(4) {
            // GDI BitBlt writes BGRA; force opaque alpha since desktop DCs leave byte 3 zeroed.
            pixels.push(Color32::from_rgb(chunk[2], chunk[1], chunk[0]));
        }

        Some(ColorImage {
            size: [captura.width as usize, captura.height as usize],
            pixels,
        })
    }

    pub fn atualizar_tick(&mut self, ctx: &Context) {
        {
            let mut lock = self.sync_state.lock().unwrap();
            lock.active = self.ativo && !self.selecionando_centro;
            lock.follow_cursor = self.modo_mouse;
            lock.capture_fps = self.fps_captura;

            let dpi = ctx.pixels_per_point();

            if self.modo_mouse {
                lock.source_width = (self.tamanho_janela / self.fator_zoom).max(10.0) as u32;
                lock.source_height = (self.tamanho_janela / self.fator_zoom).max(10.0) as u32;
            } else if let Some(rect) = self.area_fixa {
                let offset_x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
                let offset_y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };

                lock.global_center_x = (rect.center().x * dpi) as i32 + offset_x;
                lock.global_center_y = (rect.center().y * dpi) as i32 + offset_y;

                lock.source_width = ((rect.width() * dpi) / self.fator_zoom).max(10.0) as u32;
                lock.source_height = ((rect.height() * dpi) / self.fator_zoom).max(10.0) as u32;
            }
        }

        while let Ok(img) = self.rx_image.try_recv() {
            let filter = if self.pixel_art {
                TextureOptions::NEAREST
            } else {
                TextureOptions::LINEAR
            };

            if let Some(tex) = &mut self.texture {
                tex.set(img, filter);
            } else {
                self.texture = Some(ctx.load_texture("textura_lupa", img, filter));
            }
        }
    }

    pub fn exibir_ui(&mut self, ui: &mut Ui, icones: &BancoIcones, mudou: &mut bool) -> bool {
        let (toggled, reset, expanded) = cabecalho_card_com_toggle(
            ui,
            icones,
            "Lupa",
            &mut self.ativo,
            "Restaurar lupa padrão",
        );
        if reset {
            self.ativo = false;
            self.modo_mouse = true;
            self.fator_zoom = 3.0;
            self.tamanho_janela = 300.0;
            self.pixel_art = false;
            self.fps_captura = 24;
            self.area_fixa = None;
        }
        *mudou |= toggled || reset;
        if !expanded {
            return false;
        }
        ui.add_space(8.0);

        let mut start_selection = false;

        ui.horizontal(|ui| {
            ui.label("Modo");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let selected_mode = if self.modo_mouse {
                    "Seguir o mouse"
                } else {
                    "Área fixa na tela"
                };
                let combo_resp = egui::ComboBox::from_id_salt("cb_lupa_modo")
                    .selected_text(selected_mode)
                    .show_ui(ui, |ui| {
                        *mudou |= opcao_selecionavel_acessivel(
                            ui,
                            &mut self.modo_mouse,
                            true,
                            "Seguir o mouse",
                        )
                        .changed();
                        *mudou |= opcao_selecionavel_acessivel(
                            ui,
                            &mut self.modo_mouse,
                            false,
                            "Área fixa na tela",
                        )
                        .changed();
                    });
                registrar_leitura_ui(
                    ui,
                    &combo_resp.response,
                    format!("Modo da lupa, {}", selected_mode),
                );
            });
        });

        if !self.modo_mouse {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(if self.area_fixa.is_some() {
                    "Área selecionada"
                } else {
                    "Nenhuma área selecionada"
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if botao_acessivel(ui, "Escolher Área").clicked() {
                        self.selecionando_centro = true;
                        start_selection = true;
                    }
                });
            });
        }

        ui.add_space(6.0);
        rotulo_controle(ui, "Zoom");
        *mudou |= slider_com_caixa(ui, &mut self.fator_zoom, 1.0..=10.0, "x", 1);

        if self.modo_mouse {
            ui.add_space(6.0);
            rotulo_controle(ui, "Tamanho da lupa");
            *mudou |= slider_com_caixa(ui, &mut self.tamanho_janela, 150.0..=800.0, " px", 0);
        }

        ui.add_space(6.0);
        secao_avancada_acessivel(ui, "adv_lupa", "Opções avançadas", |ui| {
            rotulo_controle(ui, "Suavidade (FPS)");
            let mut fps_f32 = self.fps_captura as f32;
            if slider_com_caixa(ui, &mut fps_f32, 5.0..=60.0, " FPS", 0) {
                self.fps_captura = fps_f32.round() as u64;
                *mudou = true;
            }

            ui.add_space(6.0);
            ui.scope(|ui| {
                ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                *mudou |= checkbox_acessivel(
                    ui,
                    &mut self.pixel_art,
                    "Modo Pixel Art (sem desfoque)",
                )
                .changed();
            });
        });

        start_selection
    }

    pub fn executar_selecao_centro(&mut self, ctx: &Context) {
        if !self.selecionando_centro {
            return;
        }

        egui::Area::new(Id::new("area_selecao_centro_lupa"))
            .order(Order::Foreground)
            .fixed_pos(Pos2::new(0.0, 0.0))
            .show(ctx, |ui| {
                ctx.set_cursor_icon(CursorIcon::Crosshair);
                let response = ui.allocate_rect(ctx.screen_rect(), Sense::click_and_drag());
                let pointer_pos = ctx.input(|i| i.pointer.interact_pos());

                if response.drag_started() {
                    self.ponto_inicial = pointer_pos;
                }

                if response.dragged() {
                    if let (Some(start), Some(current)) = (self.ponto_inicial, pointer_pos) {
                        let rect = Rect::from_two_pos(start, current);
                        ui.painter()
                            .rect_filled(rect, 0.0, Color32::from_black_alpha(100));
                        ui.painter()
                            .rect_stroke(rect, 0.0, Stroke::new(2.0, Color32::GREEN));
                    }
                }

                if response.drag_stopped() {
                    if let (Some(start), Some(current)) = (self.ponto_inicial, pointer_pos) {
                        let mut rect = Rect::from_two_pos(start, current);
                        if rect.width() < 10.0 || rect.height() < 10.0 {
                            rect = Rect::from_center_size(rect.center(), Vec2::new(100.0, 100.0));
                        }
                        self.area_fixa = Some(rect);
                    }
                    self.selecionando_centro = false;
                    self.ponto_inicial = None;
                }

                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        self.area_fixa =
                            Some(Rect::from_center_size(pos, Vec2::new(100.0, 100.0)));
                    }
                    self.selecionando_centro = false;
                    self.ponto_inicial = None;
                }

                if self.ponto_inicial.is_none() {
                    ui.painter()
                        .rect_filled(ctx.screen_rect(), 0.0, Color32::from_black_alpha(150));
                    ui.painter().text(
                        ctx.screen_rect().center(),
                        Align2::CENTER_CENTER,
                        "Arraste para escolher a área da lupa ou clique para usar o tamanho padrão.",
                        FontId::proportional(22.0),
                        Color32::WHITE,
                    );
                }
            });
    }

    pub fn renderizar_janela(&self, ctx: &Context) {
        if !self.ativo || self.selecionando_centro {
            return;
        }

        let window_frame = egui::Frame::window(&ctx.style())
            .inner_margin(0.0)
            .fill(Color32::from_rgb(15, 15, 15));

        let (display_w, display_h) = if self.modo_mouse {
            (self.tamanho_janela, self.tamanho_janela)
        } else if let Some(rect) = self.area_fixa {
            let mut w = rect.width();
            let mut h = rect.height();
            let max_side = w.max(h);
            if max_side < 250.0 {
                let scale = 250.0 / max_side;
                w *= scale;
                h *= scale;
            }
            (w, h)
        } else {
            (self.tamanho_janela, self.tamanho_janela)
        };

        if self.modo_mouse {
            let mut pt = POINT { x: 0, y: 0 };
            unsafe {
                GetCursorPos(&mut pt);
            }
            let dpi = ctx.pixels_per_point();
            let offset_x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
            let offset_y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };

            let mouse_x = (pt.x - offset_x) as f32 / dpi;
            let mouse_y = (pt.y - offset_y) as f32 / dpi;

            egui::Window::new("Lupa_Flutuante")
                .fixed_pos(Pos2::new(mouse_x + 25.0, mouse_y + 25.0))
                .title_bar(false)
                .resizable(false)
                .frame(window_frame)
                .show(ctx, |ui| {
                    if let Some(tex) = &self.texture {
                        ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(Vec2::new(display_w, display_h)),
                        );
                    } else {
                        ui.allocate_exact_size(Vec2::new(display_w, display_h), Sense::hover());
                    }
                });
        } else {
            egui::Window::new("Lupa")
                .resizable(true)
                .min_size(Vec2::new(50.0, 50.0))
                .default_size(Vec2::new(display_w, display_h))
                .frame(window_frame)
                .show(ctx, |ui| {
                    let mut size = ui.available_size();
                    if size.x < 10.0 || size.y < 10.0 {
                        size = Vec2::new(display_w, display_h);
                    }
                    if let Some(tex) = &self.texture {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(size));
                    } else {
                        ui.allocate_exact_size(size, Sense::hover());
                    }
                });
        }
    }
}