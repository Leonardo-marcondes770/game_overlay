use std::sync::Arc;
use std::time::Duration;

use egui_window_glfw_passthrough::{GlfwBackend, GlfwConfig};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use glfw::Context as _;
use glow::HasContext;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Magnification::{
    MagInitialize, MagSetFullscreenColorEffect, MagUninitialize, MAGCOLOREFFECT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowA, GetSystemMetrics, LoadImageW, SendMessageW, SetWindowDisplayAffinity, ICON_BIG,
    ICON_SMALL, IMAGE_ICON, LR_SHARED, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, WM_SETICON,
};

use crate::app::{CardFuncao, GhostOverlayApp};
use crate::system::hotkeys::AcaoAtalho;

const IDLE_POLL_INTERVAL: Duration = Duration::from_millis(100);

fn configurar_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        println!("CRASH FATAL DETECTADO: {}", info);
        let identidade = MAGCOLOREFFECT {
            transform: [
                1.0, 0.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        };
        unsafe {
            MagSetFullscreenColorEffect(&identidade);
            MagUninitialize();
        }
    }));
}

fn inicializar_janela_overlay() -> GlfwBackend {
    let mut glfw_instance = glfw::init(glfw::fail_on_errors).unwrap();
    glfw_instance.window_hint(glfw::WindowHint::Floating(true));
    glfw_instance.window_hint(glfw::WindowHint::CocoaRetinaFramebuffer(false));

    let v_x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
    let v_y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
    let v_w = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
    let v_h = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };

    let mut config = GlfwConfig::default();
    config.window_title = "GhostOverlay".to_string();
    config.size = [v_w as u32, (v_h - 1) as u32];
    config.transparent_window = Some(true);
    config.opengl_window = Some(true);

    let mut backend = GlfwBackend::new(config);
    backend.window.set_decorated(false);
    backend.window.set_floating(true);
    backend.window.set_focus_on_show(false);
    backend.window.set_pos(v_x, v_y);
    backend.window.set_size(v_w, v_h - 1);

    unsafe {
        let hwnd = FindWindowA(std::ptr::null(), b"GhostOverlay\0".as_ptr());
        if hwnd != 0 {
            SetWindowDisplayAffinity(hwnd, 0x00000011); // WDA_EXCLUDEFROMCAPTURE

            let hinstance = GetModuleHandleW(std::ptr::null());
            let resource_id = 1usize as *const u16;
            let hicon_big = LoadImageW(hinstance, resource_id, IMAGE_ICON, 32, 32, LR_SHARED);
            let hicon_small = LoadImageW(hinstance, resource_id, IMAGE_ICON, 16, 16, LR_SHARED);

            if hicon_big != 0 {
                SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, hicon_big);
            }
            if hicon_small != 0 {
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, hicon_small);
            }
        }
    }

    backend
}

fn sincronizar_cursor(
    backend: &mut GlfwBackend,
    novo_cursor: egui::CursorIcon,
    ultimo_cursor: &mut egui::CursorIcon,
) {
    if novo_cursor == *ultimo_cursor {
        return;
    }
    *ultimo_cursor = novo_cursor;

    let cursor_glfw = match novo_cursor {
        egui::CursorIcon::Default => None,
        egui::CursorIcon::PointingHand => {
            Some(glfw::Cursor::standard(glfw::StandardCursor::Hand))
        }
        egui::CursorIcon::Text => {
            Some(glfw::Cursor::standard(glfw::StandardCursor::IBeam))
        }
        egui::CursorIcon::Crosshair => {
            Some(glfw::Cursor::standard(glfw::StandardCursor::Crosshair))
        }
        egui::CursorIcon::ResizeHorizontal
        | egui::CursorIcon::ResizeNwSe
        | egui::CursorIcon::ResizeNeSw => {
            Some(glfw::Cursor::standard(glfw::StandardCursor::HResize))
        }
        egui::CursorIcon::ResizeVertical => {
            Some(glfw::Cursor::standard(glfw::StandardCursor::VResize))
        }
        _ => None,
    };

    backend.window.set_cursor(cursor_glfw);
}

#[allow(deprecated)]
pub fn executar() {
    configurar_panic_hook();
    tracing_subscriber::fmt::init();
    unsafe {
        MagInitialize();
    }

    let mut backend = inicializar_janela_overlay();
    let mut gerenciador_hotkeys = crate::system::hotkeys::GerenciadorHotkeysGlobais::new();

    let gl = unsafe {
        glow::Context::from_loader_function(|s| backend.get_proc_address(s) as *const _)
    };
    let gl = Arc::new(gl);

    let egui_ctx = egui::Context::default();
    let mut egui_glow = egui_glow::Painter::new(gl.clone(), "", None, false)
        .expect("Falha ao inicializar o Egui");

    let mut app = GhostOverlayApp::new(&egui_ctx);
    let mut ultimo_cursor = egui::CursorIcon::Default;
    let mut clear_frames_remaining: u8 = 2;

    while !backend.window.should_close() {
        backend.tick();
        app.atualizar_tick(&egui_ctx);

        let pausar_globais = app.capturando_atalho.is_some();
        let erros_registro =
            gerenciador_hotkeys.sincronizar(&app.config.atalhos, pausar_globais);
        if !pausar_globais {
            app.erros_registro_atalhos = erros_registro;
        }

        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state == HotKeyState::Pressed && !pausar_globais {
                if let Some(acao) = gerenciador_hotkeys.identificar_evento(event.id) {
                    match acao {
                        AcaoAtalho::AbrirFecharOverlay => {
                            if backend.window.is_iconified() {
                                backend.window.restore();
                                app.modo_menu_interativo = true;
                            } else {
                                app.alternar_menu();
                            }
                        }
                        AcaoAtalho::DesativarOverlay => {
                            app.alternar_overlay_global();
                        }
                        AcaoAtalho::PerfilAnterior => {
                            app.voltar_perfil_anterior();
                        }
                        AcaoAtalho::ProximoPerfil => {
                            app.avancar_proximo_perfil();
                        }
                        AcaoAtalho::AlternarLeitorInterface => {
                            app.alternar_leitor_interface();
                        }
                        AcaoAtalho::AlternarAjustesImagem => {
                            app.alternar_modulo(CardFuncao::AjustesImagem);
                        }
                        AcaoAtalho::AlternarFiltroDaltonismo => {
                            app.alternar_modulo(CardFuncao::FiltroDaltonismo);
                        }
                        AcaoAtalho::AlternarMiraAuxiliar => {
                            app.alternar_modulo(CardFuncao::MiraAuxiliar);
                        }
                        AcaoAtalho::AlternarLupa => {
                            app.alternar_modulo(CardFuncao::Lupa);
                        }
                        AcaoAtalho::AlternarLeitorFixo => {
                            app.alternar_modulo(CardFuncao::LeitorFixo);
                        }
                        AcaoAtalho::AlternarLeitorMouse => {
                            app.alternar_modulo(CardFuncao::LeitorMouse);
                        }
                        AcaoAtalho::AlternarConfortoVisual => {
                            app.alternar_modulo(CardFuncao::ConfortoVisual);
                        }
                    }
                }
            }
        }

        // Se o usuário clicar no ícone da barra de tarefas para minimizar a janela
        // nativa, restaura imediatamente a camada do overlay e recolhe apenas o menu
        // para que o logo flutuante permaneça visível na tela.
        if backend.window.is_iconified() {
            backend.window.restore();
            let v_x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
            let v_y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
            let v_w = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
            let v_h = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };
            backend.window.set_pos(v_x, v_y);
            backend.window.set_size(v_w, v_h - 1);
            backend.tick();

            if app.modo_menu_interativo {
                app.alternar_menu();
            }
            clear_frames_remaining = 2;
        }

        let [fb_w, fb_h] = backend.framebuffer_size_physical;
        if fb_w == 0 || fb_h == 0 {
            backend
                .glfw
                .wait_events_timeout(IDLE_POLL_INTERVAL.as_secs_f64());
            continue;
        }

        let mut raw_input = backend.take_raw_input();
        for event in &mut raw_input.events {
            if let egui::Event::MouseWheel { delta, .. } = event {
                *delta *= 40.0;
            }
        }

        egui_ctx.begin_frame(raw_input);
        app.renderizar_ui(&egui_ctx);

        if app.deve_fechar {
            backend.window.set_should_close(true);
        }

        let full_output = egui_ctx.end_frame();
        if !full_output.platform_output.copied_text.is_empty() {
            crate::app::profile::escrever_texto_area_transferencia(
                &full_output.platform_output.copied_text,
            );
        }

        sincronizar_cursor(
            &mut backend,
            full_output.platform_output.cursor_icon,
            &mut ultimo_cursor,
        );

        let interceptar = app.deve_interceptar_mouse(&egui_ctx);
        backend.set_passthrough(!interceptar);

        let has_shapes = !full_output.shapes.is_empty();
        if has_shapes {
            clear_frames_remaining = 2;
        }

        if clear_frames_remaining > 0 || !full_output.textures_delta.is_empty() {
            unsafe {
                gl.clear_color(0.0, 0.0, 0.0, 0.0);
                gl.clear(glow::COLOR_BUFFER_BIT);
            }

            let paint_jobs =
                egui_ctx.tessellate(full_output.shapes, full_output.pixels_per_point);
            let [w, h] = backend.framebuffer_size_physical;
            egui_glow.paint_and_update_textures(
                [w, h],
                full_output.pixels_per_point,
                &paint_jobs,
                &full_output.textures_delta,
            );

            backend.window.swap_buffers();

            if !has_shapes && clear_frames_remaining > 0 {
                clear_frames_remaining -= 1;
            }
        }

        let repaint_delay = full_output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.repaint_delay)
            .unwrap_or(IDLE_POLL_INTERVAL);

        let wait_seconds = repaint_delay.min(IDLE_POLL_INTERVAL).as_secs_f64();
        backend.glfw.wait_events_timeout(wait_seconds);
    }

    gerenciador_hotkeys.desregistrar_todos();
    app.salvar_e_fechar();

    unsafe {
        MagUninitialize();
    }
    egui_glow.destroy();
}