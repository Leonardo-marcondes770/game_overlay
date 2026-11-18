// src/overlay.rs
use egui_window_glfw_passthrough::{GlfwBackend, GlfwConfig};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use glfw::Context as _;
use glow::HasContext;
use std::sync::Arc;
use windows_sys::Win32::UI::Magnification::{
    MagInitialize, MagSetFullscreenColorEffect, MagUninitialize, MAGCOLOREFFECT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowA, GetSystemMetrics, SetWindowDisplayAffinity, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

use crate::app::GhostOverlayApp;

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
            SetWindowDisplayAffinity(hwnd, 0x00000011);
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

    let hotkey_manager = GlobalHotKeyManager::new().unwrap();
    let hotkey = HotKey::new(Some(Modifiers::SHIFT), Code::F11);
    hotkey_manager
        .register(hotkey)
        .expect("Falha ao registrar atalho global");

    let gl = unsafe {
        glow::Context::from_loader_function(|s| backend.get_proc_address(s) as *const _)
    };
    let gl = Arc::new(gl);

    let egui_ctx = egui::Context::default();
    let mut egui_glow = egui_glow::Painter::new(gl.clone(), "", None, false)
        .expect("Falha ao inicializar o Egui");

    let mut app = GhostOverlayApp::new(&egui_ctx);
    let mut ultimo_cursor = egui::CursorIcon::Default;

    while !backend.window.should_close() {
        backend.tick();
        let mut raw_input = backend.take_raw_input();
        for event in &mut raw_input.events {
            if let egui::Event::MouseWheel { delta, .. } = event {
                *delta *= 40.0;
            }
        }

        app.atualizar_tick(&egui_ctx);

        if let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.id == hotkey.id() && event.state == HotKeyState::Pressed {
                app.alternar_menu();
            }
        }

        unsafe {
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
        }

        egui_ctx.begin_frame(raw_input);
        app.renderizar_ui(&egui_ctx);

        if app.deve_fechar {
            backend.window.set_should_close(true);
        }

        let full_output = egui_ctx.end_frame();
        sincronizar_cursor(
            &mut backend,
            full_output.platform_output.cursor_icon,
            &mut ultimo_cursor,
        );

        let interceptar = app.deve_interceptar_mouse(&egui_ctx);
        backend.set_passthrough(!interceptar);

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
        backend.glfw.wait_events_timeout(0.016);
    }

    app.salvar_e_fechar();

    unsafe {
        MagUninitialize();
    }
    egui_glow.destroy();
}