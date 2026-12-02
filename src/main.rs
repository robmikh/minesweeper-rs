#![windows_subsystem = "windows"]

mod colors;
mod comp_assets;
mod comp_ui;
mod minesweeper;
mod numerics;
mod visual_grid;

use minesweeper::Minesweeper;
use windows_composition::{Compositor, DispatcherQueueController, Result, Vector2};
use windows_window::Window;

const WM_SIZE: u32 = 0x0005;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_RBUTTONDOWN: u32 = 0x0204;

fn run() -> Result<()> {
    let _queue = DispatcherQueueController::create_on_current_thread()?;
    let window_width = 800;
    let window_height = 600;

    let window_size = Vector2 {
        x: window_width as f32,
        y: window_height as f32,
    };

    let compositor = Compositor::new()?;
    let root = compositor.create_container_visual();
    root.set_relative_size_adjustment(Vector2::new(1.0, 1.0));

    let mut game = Minesweeper::new(&root, &window_size);

    let window = Window::new("Minesweeper")
        .client_size(window_width, window_height)
        .no_redirection_bitmap()
        .on_message(move |_hwnd, message, _wparam, lparam| {
            match message {
                WM_SIZE => {
                    let size =
                        Vector2::new((lparam & 0xffff) as f32, ((lparam >> 16) & 0xffff) as f32);
                    game.on_parent_size_changed(&size);
                }
                WM_MOUSEMOVE => {
                    let point =
                        Vector2::new((lparam as i16) as f32, ((lparam >> 16) as i16) as f32);
                    game.on_pointer_moved(&point);
                }
                WM_LBUTTONDOWN => game.on_pointer_pressed(false, false),
                WM_RBUTTONDOWN => game.on_pointer_pressed(true, false),
                _ => {}
            }
            None
        })
        .create()?;
    let target = compositor.create_desktop_window_target(&window, false)?;
    target.set_root(&root);

    windows_window::run();
    Ok(())
}

fn main() {
    let result = run();

    // We do this for nicer HRESULT printing when errors occur.
    if let Err(error) = result {
        error.code().unwrap();
    }
}
