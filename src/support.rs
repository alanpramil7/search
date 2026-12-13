use glium::{self, Surface};
use glutin::surface::{WindowSurface};

use imgui::{ConfigFlags, Context, FontConfig, FontGlyphRanges, FontSource};
use imgui_glium_renderer::Renderer;
use imgui_winit_support::{HiDpiMode, WinitPlatform};
use imgui_winit_support::winit::{dpi::LogicalSize, event_loop::{EventLoop, ControlFlow}};
use winit::{
    event::{Event, WindowEvent},
    window::{Icon, Window, WindowAttributes},
};
use std::{
    path::Path,
    time::{Instant, Duration},
};

use crate::{app::App, clipboard};

pub struct System {
    pub event_loop: EventLoop<()>,
    pub display: glium::Display<WindowSurface>,
    pub imgui: Context,
    pub platform: WinitPlatform,
    pub renderer: Renderer,
    pub window: Window,
}

fn load_icon() -> Option<Icon> {
    let buffer = include_bytes!("../resources/icons8-magnifying-glass-tilted-left-96.png");
    if let Ok(img) = crate::stb_image::load_bytes(buffer.as_ref()) {
        let rgba_bytes = img.data().to_vec();
        return Icon::from_rgba(rgba_bytes, img.width, img.height).ok();
    } else {
        return None;
    }
}

const FONT_SIZE_PIXELS: f32 = 24.0;
const MAPLE_MONO_NF_CN: &[u8] = include_bytes!("../resources/MapleMono-NF-CN-Regular.ttf");
const MPLUS_1P_REGULAR: &[u8] = include_bytes!("../resources/mplus-1p-regular.ttf");

fn configure_fonts(imgui: &mut Context) {
    imgui.fonts().add_font(&[
        FontSource::TtfData {
            data: MAPLE_MONO_NF_CN,
            size_pixels: FONT_SIZE_PIXELS,
            config: Some(FontConfig {
                // As imgui-glium-renderer isn't gamma-correct with it's font rendering,
                // we apply an arbitrary multiplier to make the font a bit "heavier".
                // With default imgui-glow-renderer this is unnecessary.
                rasterizer_multiply: 1.2,
                // Oversampling font helps improve text rendering at expense of larger
                // font atlas texture.
                oversample_h: 2,
                oversample_v: 2,
                glyph_ranges: FontGlyphRanges::from_slice(&[
                    0x0020, 0x00FF, // Basic Latin + Latin Supplement
                    0x0100, 0x024F, // Latin Extended-A + Extended-B
                    0x0370, 0x03FF, // Greek and Coptic
                    0x0400, 0x052F, // Cyrillic + Cyrillic Supplement
                    0x2000, 0x206F, // General Punctuation
                    0x2100, 0x27BF, // Symbols, Arrows, Box Drawing, Geometric Shapes
                    0xE000, 0xF8FF, // Nerd Font Private Use Area icons
                    0xFFFD, 0xFFFD, // Replacement character
                    0,
                ]),
                ..FontConfig::default()
            }),
        },
        FontSource::TtfData {
            data: MAPLE_MONO_NF_CN,
            size_pixels: FONT_SIZE_PIXELS,
            config: Some(FontConfig {
                rasterizer_multiply: 1.2,
                oversample_h: 1,
                oversample_v: 1,
                glyph_ranges: FontGlyphRanges::chinese_simplified_common(),
                ..FontConfig::default()
            }),
        },
        FontSource::TtfData {
            data: MAPLE_MONO_NF_CN,
            size_pixels: FONT_SIZE_PIXELS,
            config: Some(FontConfig {
                rasterizer_multiply: 1.2,
                oversample_h: 1,
                oversample_v: 1,
                glyph_ranges: FontGlyphRanges::japanese(),
                ..FontConfig::default()
            }),
        },
        FontSource::TtfData {
            data: MPLUS_1P_REGULAR,
            size_pixels: FONT_SIZE_PIXELS,
            config: Some(FontConfig {
                oversample_h: 2,
                oversample_v: 2,
                glyph_ranges: FontGlyphRanges::japanese(),
                ..FontConfig::default()
            }),
        },
        FontSource::TtfData {
            data: MPLUS_1P_REGULAR,
            size_pixels: FONT_SIZE_PIXELS,
            config: Some(FontConfig {
                oversample_h: 2,
                oversample_v: 2,
                glyph_ranges: FontGlyphRanges::from_slice(&[
                    0x0370, 0x03FF, // Greek and Coptic
                    0x0400, 0x052F, // Cyrillic + Cyrillic Supplement
                    0x0E00, 0x0E7F, // Thai
                    0x2010, 0x205E, // Punctuations
                    0x2DE0, 0x2DFF, // Cyrillic Extended-A
                    0x3131, 0x3163, // Korean alphabets
                    0xA640, 0xA69F, // Cyrillic Extended-B
                    0xAC00, 0xD7A3, // Korean characters
                    0xFFFD, 0xFFFD, // Invalid
                    0,
                ]),
                ..FontConfig::default()
            }),
        },
    ]);
}

pub fn init(title: &str) -> System {
    let title = match Path::new(&title).file_name() {
        Some(file_name) => file_name.to_str().unwrap(),
        None => title,
    };

    let event_loop = EventLoop::new().expect("Failed to create EventLoop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let window_attributes = WindowAttributes::default()
        .with_title(title)
        .with_inner_size(LogicalSize::new(1400, 900))
        .with_window_icon(load_icon());

    let (window, display) = glium::backend::glutin::SimpleWindowBuilder::new()
        .set_window_builder(window_attributes)
        .build(&event_loop);

    let mut imgui = Context::create();
    imgui.set_ini_filename(None);

    if let Some(backend) = clipboard::init() {
        imgui.set_clipboard_backend(backend);
    } else {
        eprintln!("Failed to initialize clipboard");
    }

    let mut platform = WinitPlatform::new(&mut imgui);
    {
        let dpi_mode = if let Ok(factor) = std::env::var("IMGUI_EXAMPLE_FORCE_DPI_FACTOR") {
            // Allow forcing of HiDPI factor for debugging purposes
            match factor.parse::<f64>() {
                Ok(f) => HiDpiMode::Locked(f),
                Err(e) => panic!("Invalid scaling factor: {}", e),
            }
        } else {
            HiDpiMode::Default
        };

        platform.attach_window(imgui.io_mut(), &window, dpi_mode);
    }

    configure_fonts(&mut imgui);

    let renderer = Renderer::new(&mut imgui, &display).expect("Failed to initialize renderer");
    return System {
        event_loop,
        display,
        imgui,
        platform,
        renderer,
        window,
    };
}

impl System {
    pub fn main_loop(self, mut app: App) {
        let System {
            event_loop,
            display,
            mut imgui,
            mut platform,
            mut renderer,
            window,
            ..
        } = self;

        // Allow us to use PageUp and PageDown to navigate in the result window.
        imgui
            .io_mut()
            .config_flags
            .set(ConfigFlags::NAV_ENABLE_KEYBOARD, true);

        let mut last_frame = Instant::now();

        #[allow(deprecated)]
        event_loop.run(move |event, window_target| match event {
            Event::AboutToWait => {
                std::thread::sleep(Duration::from_millis(16));

                let now = Instant::now();
                imgui.io_mut().update_delta_time(now - last_frame);
                last_frame = now;

                platform
                    .prepare_frame(imgui.io_mut(), &window)
                    .expect("Failed to prepare frame");
                window.request_redraw();
            }
            Event::WindowEvent {
                event: WindowEvent::RedrawRequested,
                ..
            } => {
                // Create frame for the all important `&imgui::Ui`
                let ui = imgui.frame();

                let mut run = true;
                app.update(&mut run, ui);
                if !run {
                    window_target.exit();
                }

                // Setup for drawing
                let mut target = display.draw();

                // Renderer doesn't automatically clear window
                target.clear_color_srgb(1.0, 1.0, 1.0, 1.0);

                // Perform rendering
                platform.prepare_render(ui, &window);
                let draw_data = imgui.render();
                renderer
                    .render(&mut target, draw_data)
                    .expect("Rendering failed");
                target.finish().expect("Failed to swap buffers");

                app.process_drag_drop(imgui.io_mut());
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                if new_size.width > 0 && new_size.height > 0 {
                    display.resize((new_size.width, new_size.height));
                }
                platform.handle_event(imgui.io_mut(), &window, &event);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => window_target.exit(),
            event => {
                if !app.handle_event(&window, &event) {
                    platform.handle_event(imgui.io_mut(), &window, &event);
                }
            }
        }).expect("why did this fail?!?");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_font_atlas() {
        let start = Instant::now();
        let mut imgui = Context::create();
        configure_fonts(&mut imgui);
        let tex = imgui.fonts().build_rgba32_texture();
        let elapsed = start.elapsed();
        eprintln!("Font atlas: {}x{} ({} bytes) in {:?}", tex.width, tex.height, tex.data.len(), elapsed);
        assert!(tex.width > 0 && tex.height > 0);
        assert!(tex.width <= 8192 && tex.height <= 8192);
    }
}
