//! Opens the window of an app, also on a computer without a graphics driver.
//!
//! Wiz windows are drawn with OpenGL. Without the driver of a graphics card, as in many virtual
//! machines, Windows only has OpenGL 1.1, which is too old. DirectX 12 still works there, because
//! Windows can draw it on the processor. So it is the second choice on Windows. Nothing moves in a
//! window that the processor draws, see [`crate::motion::keep_still`].

use std::cell::RefCell;

use eframe::{AppCreator, Error, NativeOptions, Renderer};

const RENDERERS: &[(&str, Renderer)] = &[
    ("OpenGL", Renderer::Glow),
    #[cfg(windows)]
    ("DirectX 12", Renderer::Wgpu),
];

/// Opens the window and returns when it is closed, like [`eframe::run_native`]. If it cannot open,
/// a message box says why, and so does the error.
///
/// The renderer and the builder functions in `options` are not used.
pub fn run(name: &str, options: NativeOptions, create: AppCreator<'_>) -> Result<(), String> {
    open(name, options, create).inspect_err(|why| {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(name)
            .set_description(why)
            .show();
    })
}

/// The same as [`run`] without the message box, for an app that reports errors itself.
pub fn open(name: &str, options: NativeOptions, create: AppCreator<'_>) -> Result<(), String> {
    // eframe makes the app when it can draw. Until then `create` can go to the next renderer.
    let create = RefCell::new(Some(create));
    let mut reasons = String::new();
    for &(title, renderer) in RENDERERS {
        let options = NativeOptions {
            renderer,
            ..options.clone()
        };
        let app = |context: &eframe::CreationContext<'_>| {
            #[cfg(windows)]
            if let Some(state) = &context.wgpu_render_state
                && state.adapter.get_info().device_type == wgpu::DeviceType::Cpu
            {
                crate::motion::keep_still(&context.egui_ctx);
            }
            let create = create.take().expect("eframe makes the app once");
            create(context)
        };
        match eframe::run_native(name, options, Box::new(app)) {
            Ok(()) => return Ok(()),
            Err(Error::AppCreation(error)) => {
                return Err(format!("{name} could not start. {error}"));
            }
            Err(error @ (Error::Winit(_) | Error::WinitEventLoop(_))) => {
                return Err(format!("{name} could not open its window. {error}"));
            }
            Err(error) if create.borrow().is_none() => {
                return Err(format!(
                    "{name} could not draw its window any more. {error}"
                ));
            }
            Err(error) => reasons += &format!("\n{title}: {error}"),
        }
    }
    Err(format!(
        "{name} cannot draw its window on this computer. Install the driver of the graphics card, then open {name} again.\n{reasons}"
    ))
}
