//! Try both CoreWiz libraries without opening a device or contacting a server.
use eframe::egui;
use wiz_ui::{Button, Header, Icon, Product};

const PRODUCT: Product = Product::CoreWiz;
const HELP: &str = "corewiz-mounts [--inspect FILESYSTEM SOURCE]\nWithout arguments, open the mount field inspector.";

struct Inspector {
    filesystem: String,
    source: String,
}

impl Default for Inspector {
    fn default() -> Self {
        Self {
            filesystem: "cifs".into(),
            source: r"//studio/Project\040files".into(),
        }
    }
}

impl Inspector {
    fn classification(&self) -> &'static str {
        if wiz_mounts::is_network_linux_mount(self.filesystem.as_bytes(), self.source.as_bytes()) {
            "Network mount"
        } else {
            "No network rule matched"
        }
    }

    fn decoded(&self) -> String {
        let bytes = wiz_mounts::decode_mount_field(self.source.as_bytes());
        match String::from_utf8(bytes) {
            Ok(text) => format!("{text:?}"),
            Err(err) => format!("Bytes {:02x?}", err.as_bytes()),
        }
    }
}

impl eframe::App for Inspector {
    fn ui(&mut self, root: &mut egui::Ui, _: &mut eframe::Frame) {
        if root.input(|input| input.key_pressed(egui::Key::Escape)) {
            root.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        Header::new(PRODUCT).show_inside(root, |bar| {
            bar.trailing(|ui| {
                if ui
                    .add(Button::secondary(Icon::Refresh, "Reset example"))
                    .clicked()
                {
                    *self = Self::default();
                }
            });
        });
        egui::CentralPanel::default().show_inside(root, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(12.);
                ui.heading("Mount field inspector");
                ui.label("Paste Linux mountinfo fields. Only the text you enter is checked.");
                ui.add_space(12.);
                let label = ui.label("Filesystem type");
                ui.add(wiz_ui::text_edit(ui, &mut self.filesystem).desired_width(f32::INFINITY))
                    .labelled_by(label.id);
                ui.add_space(8.);
                let label = ui.label("Source field");
                ui.add(wiz_ui::text_edit(ui, &mut self.source).desired_width(f32::INFINITY))
                    .labelled_by(label.id);
                ui.add_space(12.);
                ui.separator();
                ui.add_space(8.);
                if self.filesystem.is_empty() || self.source.is_empty() {
                    ui.label("Enter both fields to see the decoded source and network check.");
                    return;
                }
                ui.colored_label(wiz_ui::palette(ui.ctx()).accent, self.classification());
                ui.monospace(self.decoded());
                ui.label(r"Octal escapes are decoded once. For example, \040 becomes a space.");
            });
        });
    }
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => (),
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{HELP}");
            return Ok(());
        }
        [flag, filesystem, source]
            if flag == "--inspect" && !filesystem.is_empty() && !source.is_empty() =>
        {
            let input = Inspector {
                filesystem: filesystem.clone(),
                source: source.clone(),
            };
            println!("{}\n{}", input.classification(), input.decoded());
            return Ok(());
        }
        _ => {
            eprintln!("{HELP}");
            std::process::exit(2);
        }
    }
    let icon = eframe::icon_data::from_png_bytes(include_bytes!(
        "../../../crates/wiz-ui/src/marks/corewiz-128.png"
    ))
    .expect("bundled CoreWiz mark");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([664., 412.])
            .with_min_inner_size([350., 280.]),
        ..Default::default()
    };
    wiz_ui::start::run(
        "CoreWiz",
        options,
        Box::new(|cc| {
            wiz_ui::configure_product(&cc.egui_ctx, PRODUCT);
            Ok(Box::new(Inspector::default()))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspect_original_bytes_and_escape_controls() {
        let mut inspector = Inspector::default();
        assert_eq!(inspector.classification(), "Network mount");
        assert_eq!(inspector.decoded(), r#""//studio/Project files""#);
        inspector.filesystem = "ext4".into();
        inspector.source = r"/data\012b".into();
        assert_eq!(inspector.classification(), "No network rule matched");
        assert_eq!(inspector.decoded(), r#""/data\nb""#);
        inspector.source = r"\377".into();
        assert_eq!(inspector.decoded(), "Bytes [ff]");
    }
}
