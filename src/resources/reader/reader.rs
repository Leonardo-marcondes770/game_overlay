//! Screen text capture (Windows OCR), optional online translation, dedicated
//! text-to-speech worker with instant stop/cancellation, on-screen visualizers,
//! and UI narration.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use egui::{
    Align2, Area, Color32, Context, CursorIcon, FontId, Frame, Id, Margin, Order, Pos2, Rect,
    RichText, Rounding, Sense, Stroke, Ui,
};
use tts::Tts;
use windows::core::h;
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetSystemMetrics, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

use crate::app::icons::BancoIcones;
use crate::app::theme::{
    botao_acessivel, cabecalho_card_com_toggle, checkbox_acessivel, opcao_selecionavel_acessivel,
    registrar_leitura_ui, rotulo_controle, secao_avancada_acessivel, sense_focavel,
    slider_com_caixa, texto_acessivel, COR_BRANCO, COR_CIANO, COR_FUNDO_INPUT, COR_FUNDO_SIDEBAR,
};
use crate::system::screen_capture::capturar_regiao_bgra;

const CURSOR_IDLE_TRIGGER_MS: u64 = 500;
const CURSOR_MOVE_TOLERANCE_PX: i32 = 5;
const EMPTY_TEXT_PLACEHOLDER: &str = "Nenhum texto lido ainda.";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OcrSource {
    Fixed,
    Mouse,
}

enum OcrWorkerMessage {
    ProcessRect {
        source: OcrSource,
        rect: Rect,
        translate: bool,
        target_lang: String,
        generation: u64,
    },
}

enum TtsWorkerMessage {
    Speak { text: String, generation: u64 },
    Stop,
    UpdateConfig { volume: f32, rate: f32, pitch: f32 },
}

fn are_texts_similar(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }

    let clean_a: String = a.chars().filter(|c| c.is_alphanumeric()).collect();
    let clean_b: String = b.chars().filter(|c| c.is_alphanumeric()).collect();

    if clean_a == clean_b {
        return true;
    }

    let a_chars: Vec<char> = clean_a.chars().collect();
    let b_chars: Vec<char> = clean_b.chars().collect();
    let len_a = a_chars.len();
    let len_b = b_chars.len();

    if len_a == 0 || len_b == 0 {
        return false;
    }

    let diff = (len_a as i32 - len_b as i32).abs();
    if diff > (len_a.max(len_b) as i32 / 4).max(3) {
        return false;
    }

    let mut d = vec![vec![0; len_b + 1]; len_a + 1];
    for i in 0..=len_a {
        d[i][0] = i;
    }
    for j in 0..=len_b {
        d[0][j] = j;
    }

    for i in 1..=len_a {
        for j in 1..=len_b {
            let cost = if a_chars[i - 1] == b_chars[j - 1] {
                0
            } else {
                1
            };
            d[i][j] = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
        }
    }

    let max_len = len_a.max(len_b) as f32;
    let dist = d[len_a][len_b] as f32;
    (1.0 - (dist / max_len)) > 0.85
}

pub struct GerenciadorLeitor {
    pub ativo_fixo: bool,
    pub ativo_mouse: bool,
    pub mostrar_visualizador_fixo: bool,
    pub mostrar_visualizador_mouse: bool,
    pub texto_extraido_fixo: String,
    pub texto_extraido_mouse: String,

    pub modo_selecao: bool,
    pub regiao_selecionada: Option<Rect>,
    pub processar_pendente: bool,
    start_point: Option<Pos2>,

    pub leitura_periodica: bool,
    pub intervalo_leitura: f32,
    last_periodic_trigger: Instant,

    pub largura_area_mouse: f32,
    pub altura_area_mouse: f32,
    pub offset_x_mouse: f32,
    pub offset_y_mouse: f32,
    last_cursor_pos: (i32, i32),
    cursor_idle_since: Instant,
    already_read_at_cursor: bool,

    pub tts_volume: f32,
    pub tts_velocidade: f32,
    pub tts_pitch: f32,

    pub traduzir: bool,
    pub idioma_destino: String,

    ocr_busy: Arc<AtomicBool>,
    speech_generation: Arc<AtomicU64>,
    tx_ocr: Sender<OcrWorkerMessage>,
    tx_tts: Sender<TtsWorkerMessage>,
}

impl GerenciadorLeitor {
    pub fn new(ctx: Context) -> Self {
        let (tx_ocr, rx_ocr) = channel::<OcrWorkerMessage>();
        let (tx_tts, rx_tts) = channel::<TtsWorkerMessage>();
        let ocr_busy = Arc::new(AtomicBool::new(false));
        let speech_generation = Arc::new(AtomicU64::new(1));

        // Dedicated speech synthesis thread so StopSpeech is never blocked by OCR or HTTP.
        let tts_gen_ref = Arc::clone(&speech_generation);
        thread::spawn(move || {
            let mut tts = Tts::default().ok();

            while let Ok(msg) = rx_tts.recv() {
                match msg {
                    TtsWorkerMessage::UpdateConfig {
                        volume,
                        rate,
                        pitch,
                    } => {
                        if let Some(ref mut engine) = tts {
                            let _ = engine.set_volume(volume);
                            let _ = engine.set_rate(rate);
                            let _ = engine.set_pitch(pitch);
                        }
                    }
                    TtsWorkerMessage::Speak { text, generation } => {
                        if tts_gen_ref.load(Ordering::Acquire) != generation {
                            continue;
                        }
                        if let Some(ref mut engine) = tts {
                            let _ = engine.speak(&text, true);
                        }
                    }
                    TtsWorkerMessage::Stop => {
                        if let Some(ref mut engine) = tts {
                            let _ = engine.stop();
                        }
                    }
                }
            }
        });

        // Dedicated OCR and HTTP translation worker thread.
        let worker_busy = Arc::clone(&ocr_busy);
        let worker_gen = Arc::clone(&speech_generation);
        let worker_tx_tts = tx_tts.clone();
        let worker_ctx = ctx.clone();

        thread::spawn(move || {
            let ocr_engine = Language::CreateLanguage(h!("pt-BR"))
                .ok()
                .and_then(|lang| OcrEngine::TryCreateFromLanguage(&lang).ok())
                .or_else(|| OcrEngine::TryCreateFromUserProfileLanguages().ok());

            let mut last_raw_fixed = String::new();
            let mut last_raw_mouse = String::new();

            while let Ok(msg) = rx_ocr.recv() {
                match msg {
                    OcrWorkerMessage::ProcessRect {
                        source,
                        rect,
                        translate,
                        target_lang,
                        generation,
                    } => {
                        if let Some(ref engine) = ocr_engine {
                            if let Some(extracted) =
                                Self::capture_and_ocr(rect, &worker_ctx, engine)
                            {
                                let cleaned = extracted.trim().to_string();
                                let last_raw = match source {
                                    OcrSource::Fixed => &mut last_raw_fixed,
                                    OcrSource::Mouse => &mut last_raw_mouse,
                                };

                                if !cleaned.is_empty() && !are_texts_similar(&cleaned, last_raw) {
                                    *last_raw = cleaned.clone();
                                    let mut spoken_text = cleaned;

                                    if translate
                                        && worker_gen.load(Ordering::Acquire) == generation
                                    {
                                        if let Some(translated) =
                                            crate::resources::reader::translator::traduzir_texto(
                                                &spoken_text,
                                                "auto",
                                                &target_lang,
                                            )
                                        {
                                            spoken_text = translated;
                                        }
                                    }

                                    let key = match source {
                                        OcrSource::Fixed => "ocr_texto_fixo_key",
                                        OcrSource::Mouse => "ocr_texto_mouse_key",
                                    };
                                    worker_ctx.data_mut(|d| {
                                        d.insert_temp(Id::new(key), spoken_text.clone())
                                    });

                                    // Only speak if the user has not stopped or superseded this read.
                                    if worker_gen.load(Ordering::Acquire) == generation {
                                        let _ = worker_tx_tts.send(TtsWorkerMessage::Speak {
                                            text: spoken_text,
                                            generation,
                                        });
                                    }
                                }
                            }
                        }
                        worker_busy.store(false, Ordering::Release);
                        worker_ctx.request_repaint();
                    }
                }
            }
        });

        Self {
            ativo_fixo: false,
            ativo_mouse: false,
            mostrar_visualizador_fixo: true,
            mostrar_visualizador_mouse: true,
            texto_extraido_fixo: String::from(EMPTY_TEXT_PLACEHOLDER),
            texto_extraido_mouse: String::from(EMPTY_TEXT_PLACEHOLDER),

            modo_selecao: false,
            regiao_selecionada: None,
            processar_pendente: false,
            start_point: None,

            leitura_periodica: false,
            intervalo_leitura: 3.0,
            last_periodic_trigger: Instant::now(),

            largura_area_mouse: 350.0,
            altura_area_mouse: 80.0,
            offset_x_mouse: 0.0,
            offset_y_mouse: 0.0,
            last_cursor_pos: (0, 0),
            cursor_idle_since: Instant::now(),
            already_read_at_cursor: false,

            tts_volume: 1.0,
            tts_velocidade: 1.0,
            tts_pitch: 1.0,

            traduzir: false,
            idioma_destino: "pt".to_string(),

            ocr_busy,
            speech_generation,
            tx_ocr,
            tx_tts,
        }
    }

    fn next_speech_generation(&self) -> u64 {
        self.speech_generation.fetch_add(1, Ordering::AcqRel) + 1
    }

    /// Computes the cursor-relative detection rectangle in logical screen coordinates,
    /// shared identically between OCR capture and the on-screen visualizer frame.
    fn rect_area_mouse(&self, mouse_x: f32, mouse_y: f32) -> Rect {
        let half_w = self.largura_area_mouse / 2.0;
        let half_h = self.altura_area_mouse / 2.0;
        let center_x = mouse_x + self.offset_x_mouse;
        let center_y = mouse_y + self.offset_y_mouse;

        Rect::from_min_max(
            Pos2::new(center_x - half_w, center_y - half_h),
            Pos2::new(center_x + half_w, center_y + half_h),
        )
    }

    /// Speaks an overlay interface label/state using the dedicated TTS worker.
    pub fn falar_interface(&self, texto: &str) {
        if !texto.trim().is_empty() {
            let generation = self.next_speech_generation();
            let _ = self.tx_tts.send(TtsWorkerMessage::Speak {
                text: texto.to_string(),
                generation,
            });
        }
    }

    /// Immediately stops ongoing narration and cancels any pending in-flight OCR/translation speech.
    pub fn parar_leitura(&self) {
        self.next_speech_generation();
        let _ = self.tx_tts.send(TtsWorkerMessage::Stop);
    }

    /// Resets both fixed and cursor-hover screen readers to their default states.
    pub fn resetar_tudo(&mut self) {
        self.ativo_fixo = false;
        self.ativo_mouse = false;
        self.mostrar_visualizador_fixo = true;
        self.mostrar_visualizador_mouse = true;
        self.tts_volume = 1.0;
        self.tts_velocidade = 1.0;
        self.tts_pitch = 1.0;
        self.leitura_periodica = false;
        self.intervalo_leitura = 3.0;
        self.largura_area_mouse = 350.0;
        self.altura_area_mouse = 80.0;
        self.offset_x_mouse = 0.0;
        self.offset_y_mouse = 0.0;
        self.traduzir = false;
        self.idioma_destino = "pt".to_string();
        self.regiao_selecionada = None;
        self.texto_extraido_fixo = String::from(EMPTY_TEXT_PLACEHOLDER);
        self.texto_extraido_mouse = String::from(EMPTY_TEXT_PLACEHOLDER);
        self.parar_leitura();
        self.atualizar_config_tts();
    }

    pub fn atualizar_tick(&mut self, ctx: &Context) {
        let ocr_idle = !self.ocr_busy.load(Ordering::Acquire);

        if self.ativo_fixo {
            if self.processar_pendente && self.regiao_selecionada.is_some() {
                if ocr_idle {
                    self.trigger_ocr(OcrSource::Fixed, self.regiao_selecionada.unwrap());
                    self.processar_pendente = false;
                } else {
                    ctx.request_repaint_after(Duration::from_millis(25));
                }
            } else if self.leitura_periodica && self.regiao_selecionada.is_some() {
                let elapsed = self.last_periodic_trigger.elapsed().as_secs_f32();
                if elapsed >= self.intervalo_leitura {
                    if ocr_idle {
                        self.last_periodic_trigger = Instant::now();
                        self.trigger_ocr(OcrSource::Fixed, self.regiao_selecionada.unwrap());
                        ctx.request_repaint_after(Duration::from_secs_f32(
                            self.intervalo_leitura.max(0.1),
                        ));
                    } else {
                        ctx.request_repaint_after(Duration::from_millis(25));
                    }
                } else {
                    let remaining = (self.intervalo_leitura - elapsed).max(0.05);
                    ctx.request_repaint_after(Duration::from_secs_f32(remaining));
                }
            }
        }

        let ocr_idle_for_mouse = !self.ocr_busy.load(Ordering::Acquire);
        if self.ativo_mouse && !self.modo_selecao {
            let mut pt = POINT { x: 0, y: 0 };
            unsafe {
                GetCursorPos(&mut pt);
            }

            let dx = (pt.x - self.last_cursor_pos.0).abs();
            let dy = (pt.y - self.last_cursor_pos.1).abs();

            if dx > CURSOR_MOVE_TOLERANCE_PX || dy > CURSOR_MOVE_TOLERANCE_PX {
                self.last_cursor_pos = (pt.x, pt.y);
                self.cursor_idle_since = Instant::now();
                self.already_read_at_cursor = false;
            } else if !self.already_read_at_cursor
                && self.cursor_idle_since.elapsed()
                    >= Duration::from_millis(CURSOR_IDLE_TRIGGER_MS)
                && ocr_idle_for_mouse
            {
                let dpi = ctx.pixels_per_point();
                let offset_x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
                let offset_y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };

                let mouse_x = (pt.x - offset_x) as f32 / dpi;
                let mouse_y = (pt.y - offset_y) as f32 / dpi;

                let cursor_rect = self.rect_area_mouse(mouse_x, mouse_y);

                self.trigger_ocr(OcrSource::Mouse, cursor_rect);
                self.already_read_at_cursor = true;
            }

            let poll_interval = if self.mostrar_visualizador_mouse {
                Duration::from_millis(16)
            } else {
                Duration::from_millis(50)
            };
            ctx.request_repaint_after(poll_interval);
        }

        ctx.data(|d| {
            if let Some(text) = d.get_temp::<String>(Id::new("ocr_texto_fixo_key")) {
                self.texto_extraido_fixo = text;
            }
            if let Some(text) = d.get_temp::<String>(Id::new("ocr_texto_mouse_key")) {
                self.texto_extraido_mouse = text;
            }
        });
    }

    fn trigger_ocr(&mut self, source: OcrSource, rect: Rect) {
        let generation = self.next_speech_generation();
        self.ocr_busy.store(true, Ordering::Release);
        let _ = self.tx_ocr.send(OcrWorkerMessage::ProcessRect {
            source,
            rect,
            translate: self.traduzir,
            target_lang: self.idioma_destino.clone(),
            generation,
        });
    }

    pub fn atualizar_config_tts(&self) {
        let _ = self.tx_tts.send(TtsWorkerMessage::UpdateConfig {
            volume: self.tts_volume,
            rate: self.tts_velocidade,
            pitch: self.tts_pitch,
        });
    }

    /// Renders the collapsible Fixed-Region Screen Reader card UI.
    pub fn exibir_ui_fixo(
        &mut self,
        ui: &mut Ui,
        _ctx: &Context,
        icones: &BancoIcones,
        mudou: &mut bool,
    ) -> bool {
        let (toggled, reset, expanded) = cabecalho_card_com_toggle(
            ui,
            icones,
            "Leitor Fixo",
            &mut self.ativo_fixo,
            "Restaurar leitor fixo",
        );
        if toggled && !self.ativo_fixo {
            self.parar_leitura();
        }
        if reset {
            self.ativo_fixo = false;
            self.mostrar_visualizador_fixo = true;
            self.leitura_periodica = false;
            self.intervalo_leitura = 3.0;
            self.regiao_selecionada = None;
            self.texto_extraido_fixo = String::from(EMPTY_TEXT_PLACEHOLDER);
            self.parar_leitura();
        }
        *mudou |= toggled || reset;

        if !expanded {
            return false;
        }
        ui.add_space(8.0);

        let mut start_selection = false;

        ui.horizontal(|ui| {
            if botao_acessivel(ui, "Selecionar Área").clicked() {
                self.modo_selecao = true;
                self.start_point = None;
                start_selection = true;
            }
            if self.regiao_selecionada.is_some() && botao_acessivel(ui, "Limpar Área").clicked() {
                self.regiao_selecionada = None;
                self.texto_extraido_fixo = String::from(EMPTY_TEXT_PLACEHOLDER);
                *mudou = true;
            }
        });

        if self.regiao_selecionada.is_some() {
            ui.add_space(4.0);
            ui.scope(|ui| {
                ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                *mudou |= checkbox_acessivel(
                    ui,
                    &mut self.mostrar_visualizador_fixo,
                    "Mostrar área na tela",
                )
                .changed();
            });
        }

        ui.add_space(6.0);
        self.render_translation_and_voice_controls(
            ui,
            "fixo",
            &self.texto_extraido_fixo.clone(),
            mudou,
        );

        ui.add_space(6.0);
        secao_avancada_acessivel(ui, "adv_leitor_fixo", "Opções avançadas", |ui| {
            ui.scope(|ui| {
                ui.visuals_mut().selection.bg_fill = COR_BRANCO;
                *mudou |= checkbox_acessivel(
                    ui,
                    &mut self.leitura_periodica,
                    "Leitura automática contínua",
                )
                .changed();
            });

            if self.leitura_periodica {
                ui.add_space(4.0);
                rotulo_controle(ui, "Intervalo entre leituras");
                *mudou |= slider_com_caixa(ui, &mut self.intervalo_leitura, 1.0..=15.0, " s", 1);
            }

            ui.add_space(6.0);
            self.render_advanced_voice_sliders(ui, mudou);
        });

        start_selection
    }

    /// Renders the collapsible Cursor-Hover Screen Reader card UI.
    pub fn exibir_ui_mouse(
        &mut self,
        ui: &mut Ui,
        _ctx: &Context,
        icones: &BancoIcones,
        mudou: &mut bool,
    ) -> bool {
        let (toggled, reset, expanded) = cabecalho_card_com_toggle(
            ui,
            icones,
            "Leitor de Mouse",
            &mut self.ativo_mouse,
            "Restaurar leitor de mouse",
        );
        if toggled && !self.ativo_mouse {
            self.parar_leitura();
        }
        if reset {
            self.ativo_mouse = false;
            self.mostrar_visualizador_mouse = true;
            self.largura_area_mouse = 350.0;
            self.altura_area_mouse = 80.0;
            self.offset_x_mouse = 0.0;
            self.offset_y_mouse = 0.0;
            self.texto_extraido_mouse = String::from(EMPTY_TEXT_PLACEHOLDER);
            self.parar_leitura();
        }
        *mudou |= toggled || reset;

        if !expanded {
            return false;
        }
        ui.add_space(8.0);

        texto_acessivel(ui, "Pare o cursor sobre um texto por 0,5s para ouvir.");
        ui.add_space(4.0);

        ui.scope(|ui| {
            ui.visuals_mut().selection.bg_fill = COR_BRANCO;
            *mudou |= checkbox_acessivel(
                ui,
                &mut self.mostrar_visualizador_mouse,
                "Mostrar área ao redor do cursor",
            )
            .changed();
        });

        ui.add_space(6.0);
        self.render_translation_and_voice_controls(
            ui,
            "mouse",
            &self.texto_extraido_mouse.clone(),
            mudou,
        );

        ui.add_space(6.0);
        secao_avancada_acessivel(ui, "adv_leitor_mouse", "Opções avançadas", |ui| {
            rotulo_controle(ui, "Largura da área ao redor do mouse");
            *mudou |= slider_com_caixa(ui, &mut self.largura_area_mouse, 50.0..=1000.0, " px", 0);

            ui.add_space(4.0);
            rotulo_controle(ui, "Altura da área ao redor do mouse");
            *mudou |= slider_com_caixa(ui, &mut self.altura_area_mouse, 30.0..=500.0, " px", 0);

            ui.add_space(6.0);
            let above_y = -(self.altura_area_mouse / 2.0 + 18.0);
            let below_y = self.altura_area_mouse / 2.0 + 18.0;
            let right_x = self.largura_area_mouse / 2.0 + 22.0;
            let left_x = -(self.largura_area_mouse / 2.0 + 22.0);

            let mut preset_idx = if self.offset_x_mouse.abs() < 0.5 && self.offset_y_mouse.abs() < 0.5 {
                0
            } else if self.offset_x_mouse.abs() < 0.5 && (self.offset_y_mouse - above_y).abs() < 1.0 {
                1
            } else if self.offset_x_mouse.abs() < 0.5 && (self.offset_y_mouse - below_y).abs() < 1.0 {
                2
            } else if (self.offset_x_mouse - right_x).abs() < 1.0 && self.offset_y_mouse.abs() < 0.5 {
                3
            } else if (self.offset_x_mouse - left_x).abs() < 1.0 && self.offset_y_mouse.abs() < 0.5 {
                4
            } else {
                5
            };

            let preset_label = match preset_idx {
                0 => "Centralizada",
                1 => "Acima do cursor",
                2 => "Abaixo do cursor",
                3 => "À direita do cursor",
                4 => "À esquerda do cursor",
                _ => "Personalizada",
            };

            ui.horizontal(|ui| {
                ui.label("Posição da caixa");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let combo_resp = egui::ComboBox::from_id_salt("cb_leitor_mouse_offset")
                        .selected_text(preset_label)
                        .show_ui(ui, |ui| {
                            if opcao_selecionavel_acessivel(ui, &mut preset_idx, 0, "Centralizada")
                                .changed()
                            {
                                self.offset_x_mouse = 0.0;
                                self.offset_y_mouse = 0.0;
                                *mudou = true;
                            }
                            if opcao_selecionavel_acessivel(
                                ui,
                                &mut preset_idx,
                                1,
                                "Acima do cursor",
                            )
                            .changed()
                            {
                                self.offset_x_mouse = 0.0;
                                self.offset_y_mouse = above_y;
                                *mudou = true;
                            }
                            if opcao_selecionavel_acessivel(
                                ui,
                                &mut preset_idx,
                                2,
                                "Abaixo do cursor",
                            )
                            .changed()
                            {
                                self.offset_x_mouse = 0.0;
                                self.offset_y_mouse = below_y;
                                *mudou = true;
                            }
                            if opcao_selecionavel_acessivel(
                                ui,
                                &mut preset_idx,
                                3,
                                "À direita do cursor",
                            )
                            .changed()
                            {
                                self.offset_x_mouse = right_x;
                                self.offset_y_mouse = 0.0;
                                *mudou = true;
                            }
                            if opcao_selecionavel_acessivel(
                                ui,
                                &mut preset_idx,
                                4,
                                "À esquerda do cursor",
                            )
                            .changed()
                            {
                                self.offset_x_mouse = left_x;
                                self.offset_y_mouse = 0.0;
                                *mudou = true;
                            }
                        });
                    registrar_leitura_ui(
                        ui,
                        &combo_resp.response,
                        format!("Posição da caixa do mouse, {}", preset_label),
                    );
                });
            });

            ui.add_space(4.0);
            rotulo_controle(ui, "Deslocamento horizontal (X)");
            *mudou |= slider_com_caixa(ui, &mut self.offset_x_mouse, -500.0..=500.0, " px", 0);

            ui.add_space(4.0);
            rotulo_controle(ui, "Deslocamento vertical (Y)");
            *mudou |= slider_com_caixa(ui, &mut self.offset_y_mouse, -500.0..=500.0, " px", 0);

            ui.add_space(6.0);
            self.render_advanced_voice_sliders(ui, mudou);
        });

        false
    }

    fn render_translation_and_voice_controls(
        &mut self,
        ui: &mut Ui,
        id_prefix: &str,
        last_text: &str,
        mudou: &mut bool,
    ) {
        ui.scope(|ui| {
            ui.visuals_mut().selection.bg_fill = COR_BRANCO;
            *mudou |= checkbox_acessivel(ui, &mut self.traduzir, "Traduzir texto antes de ler")
                .changed();
        });

        if self.traduzir {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label("Idioma");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let selected_label = match self.idioma_destino.as_str() {
                        "pt" => "Português",
                        "en" => "Inglês",
                        "es" => "Espanhol",
                        _ => "Português",
                    };
                    let combo_resp = egui::ComboBox::from_id_salt(format!(
                        "cb_leitor_idioma_{}",
                        id_prefix
                    ))
                    .selected_text(selected_label)
                    .show_ui(ui, |ui| {
                        *mudou |= opcao_selecionavel_acessivel(
                            ui,
                            &mut self.idioma_destino,
                            "pt".to_string(),
                            "Português",
                        )
                        .changed();
                        *mudou |= opcao_selecionavel_acessivel(
                            ui,
                            &mut self.idioma_destino,
                            "en".to_string(),
                            "Inglês",
                        )
                        .changed();
                        *mudou |= opcao_selecionavel_acessivel(
                            ui,
                            &mut self.idioma_destino,
                            "es".to_string(),
                            "Espanhol",
                        )
                        .changed();
                    });
                    registrar_leitura_ui(
                        ui,
                        &combo_resp.response,
                        format!("Seletor de idioma, {}", selected_label),
                    );
                });
            });
        }

        ui.add_space(6.0);
        rotulo_controle(ui, "Volume da voz");
        let mut vol_pct = self.tts_volume * 100.0;
        if slider_com_caixa(ui, &mut vol_pct, 0.0..=100.0, "%", 0) {
            self.tts_volume = vol_pct / 100.0;
            self.atualizar_config_tts();
            *mudou = true;
        }

        ui.add_space(8.0);
        ui.label(RichText::new("Último texto lido").color(Color32::WHITE).strong());
        ui.add_space(4.0);

        Frame::none()
            .fill(COR_FUNDO_INPUT)
            .rounding(4.0)
            .inner_margin(Margin::same(8.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let text_resp =
                    ui.add(egui::Label::new(last_text).wrap().sense(sense_focavel()));
                registrar_leitura_ui(ui, &text_resp, format!("Último texto lido: {}", last_text));
            });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if botao_acessivel(ui, "Ouvir Novamente").clicked() {
                if !last_text.is_empty() && last_text != EMPTY_TEXT_PLACEHOLDER {
                    let generation = self.next_speech_generation();
                    let _ = self.tx_tts.send(TtsWorkerMessage::Speak {
                        text: last_text.to_string(),
                        generation,
                    });
                }
            }

            if botao_acessivel(ui, "Parar Leitura").clicked() {
                self.parar_leitura();
            }
        });
    }

    fn render_advanced_voice_sliders(&mut self, ui: &mut Ui, mudou: &mut bool) {
        let mut voice_changed = false;

        rotulo_controle(ui, "Velocidade da fala");
        voice_changed |= slider_com_caixa(ui, &mut self.tts_velocidade, 0.5..=2.0, "x", 1);

        ui.add_space(4.0);
        rotulo_controle(ui, "Tom da voz");
        voice_changed |= slider_com_caixa(ui, &mut self.tts_pitch, 0.5..=2.0, "x", 1);

        if voice_changed {
            self.atualizar_config_tts();
            *mudou = true;
        }
    }

    /// Renders clean on-screen capture area frames for the active Fixed and Cursor readers.
    pub fn renderizar_visualizador(&self, ctx: &Context) {
        if self.modo_selecao {
            return;
        }

        let show_fixed = self.ativo_fixo
            && self.mostrar_visualizador_fixo
            && self.regiao_selecionada.is_some();
        let show_mouse = self.ativo_mouse && self.mostrar_visualizador_mouse;

        if !show_fixed && !show_mouse {
            return;
        }

        let painter = ctx.layer_painter(egui::LayerId::new(
            Order::Foreground,
            Id::new("ghost_leitor_visualizador"),
        ));

        let fill_tint = Color32::from_rgba_unmultiplied(1, 208, 205, 16);
        let badge_bg = Color32::from_rgba_unmultiplied(
            COR_FUNDO_SIDEBAR.r(),
            COR_FUNDO_SIDEBAR.g(),
            COR_FUNDO_SIDEBAR.b(),
            215,
        );

        if show_fixed {
            if let Some(rect) = self.regiao_selecionada {
                painter.rect_filled(rect, Rounding::same(3.0), fill_tint);
                painter.rect_stroke(rect, Rounding::same(3.0), Stroke::new(2.0, COR_CIANO));

                let badge_rect = Rect::from_min_size(
                    Pos2::new(rect.min.x, (rect.min.y - 20.0).max(2.0)),
                    egui::vec2(76.0, 18.0),
                );
                painter.rect_filled(badge_rect, Rounding::same(3.0), badge_bg);
                painter.text(
                    badge_rect.center(),
                    Align2::CENTER_CENTER,
                    "Leitor Fixo",
                    FontId::proportional(11.0),
                    COR_CIANO,
                );
            }
        }

        if show_mouse {
            let mut pt = POINT { x: 0, y: 0 };
            unsafe {
                GetCursorPos(&mut pt);
            }
            let dpi = ctx.pixels_per_point();
            let offset_x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
            let offset_y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };

            let mouse_x = (pt.x - offset_x) as f32 / dpi;
            let mouse_y = (pt.y - offset_y) as f32 / dpi;

            let rect_mouse = self.rect_area_mouse(mouse_x, mouse_y);

            painter.rect_filled(rect_mouse, Rounding::same(3.0), fill_tint);
            painter.rect_stroke(
                rect_mouse,
                Rounding::same(3.0),
                Stroke::new(1.5, COR_CIANO),
            );
        }
    }

    pub fn executar_selecao_invisivel(&mut self, ctx: &Context) {
        if !self.modo_selecao {
            return;
        }
        Area::new(Id::new("area_invisivel"))
            .order(Order::Foreground)
            .fixed_pos(Pos2::new(0.0, 0.0))
            .show(ctx, |ui| {
                ctx.set_cursor_icon(CursorIcon::Crosshair);
                let response = ui.allocate_rect(ctx.screen_rect(), Sense::drag());
                let pointer_pos = ctx.input(|i| i.pointer.interact_pos());

                if response.drag_started() {
                    self.start_point = pointer_pos;
                }
                if response.dragged() {
                    if let (Some(start), Some(current)) = (self.start_point, pointer_pos) {
                        let rect = Rect::from_two_pos(start, current);
                        ui.painter().rect_filled(
                            rect,
                            0.0,
                            Color32::from_rgba_unmultiplied(1, 208, 205, 35),
                        );
                        ui.painter()
                            .rect_stroke(rect, 0.0, Stroke::new(2.0, COR_CIANO));
                    }
                }
                if response.drag_stopped() {
                    if let (Some(start), Some(current)) = (self.start_point, pointer_pos) {
                        let rect = Rect::from_two_pos(start, current);
                        if rect.width() > 10.0 && rect.height() > 10.0 {
                            self.regiao_selecionada = Some(rect);
                            self.processar_pendente = true;
                        }
                    }
                    self.modo_selecao = false;
                }
            });
    }

    fn capture_and_ocr(rect: Rect, ctx: &Context, engine: &OcrEngine) -> Option<String> {
        let dpi = ctx.pixels_per_point();
        let offset_x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
        let offset_y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };

        let global_x = (rect.min.x * dpi) as i32 + offset_x;
        let global_y = (rect.min.y * dpi) as i32 + offset_y;
        let w = (rect.width() * dpi).round().max(1.0) as u32;
        let h = (rect.height() * dpi).round().max(1.0) as u32;

        let mut captura = capturar_regiao_bgra(global_x, global_y, w, h)?;

        for px in captura.pixels.chunks_exact_mut(4) {
            px[3] = 255;
        }

        let writer = DataWriter::new().ok()?;
        writer.WriteBytes(&captura.pixels).ok()?;
        let buffer = writer.DetachBuffer().ok()?;

        let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
            &buffer,
            BitmapPixelFormat::Bgra8,
            captura.width as i32,
            captura.height as i32,
            BitmapAlphaMode::Premultiplied,
        )
        .ok()?;

        let result = engine.RecognizeAsync(&bitmap).ok()?.get().ok()?;
        let text = result.Text().ok()?.to_string_lossy();

        if text.trim().is_empty() {
            None
        } else {
            Some(text)
        }
    }
}