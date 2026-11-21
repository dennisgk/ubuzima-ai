//! Shared control hierarchy. Original Lucide SVGs, rendered by Material3 buttons.
use eframe::egui::{self, Color32};
use egui_material3::{MaterialButton, MaterialIconButton};

#[derive(Clone, Copy, Debug)]
pub enum Icon {
    Copy,
    Speak,
    Translate,
    Image,
    Mic,
    Send,
    Stop,
    Close,
    Share,
    Edit,
    Delete,
    Download,
    History,
    Eye,
    Add,
    Back,
    Menu,
    Play,
    Form,
    Messages,
    Folder,
    Check,
    More,
}
impl Icon {
    pub fn svg(self) -> &'static str {
        macro_rules! svg {
            ($name:literal) => {
                include_str!(concat!("../../../assets/icons/lucide/", $name, ".svg"))
            };
        }
        match self {
            Self::Copy => svg!("copy"),
            Self::Speak => svg!("volume-2"),
            Self::Translate => svg!("languages"),
            Self::Image => svg!("image-plus"),
            Self::Mic => svg!("mic"),
            Self::Send => svg!("send-horizontal"),
            Self::Stop => svg!("square"),
            Self::Close => svg!("x"),
            Self::Share => svg!("share-2"),
            Self::Edit => svg!("pencil"),
            Self::Delete => svg!("trash"),
            Self::Download => svg!("download"),
            Self::History => svg!("messages-square"),
            Self::Eye => svg!("eye"),
            Self::Add => svg!("plus"),
            Self::Back => svg!("arrow-left"),
            Self::Menu => svg!("menu"),
            Self::Play => svg!("play"),
            Self::Form => svg!("clipboard-list"),
            Self::Messages => svg!("messages-square"),
            Self::Folder => svg!("folder"),
            Self::Check => svg!("check"),
            Self::More => svg!("ellipsis"),
        }
    }
}
#[derive(Clone, Copy)]
pub enum Emphasis {
    Quiet,
    Secondary,
    Primary,
    Destructive,
}

pub fn icon(
    ui: &mut egui::Ui,
    glyph: Icon,
    label: impl Into<String>,
    emphasis: Emphasis,
    enabled: bool,
) -> egui::Response {
    let label = label.into();
    let color = if !enabled {
        Color32::from_rgb(162, 176, 185)
    } else {
        match emphasis {
            Emphasis::Primary => Color32::WHITE,
            Emphasis::Destructive => Color32::from_rgb(167, 54, 54),
            _ => Color32::from_rgb(48, 77, 91),
        }
    };
    let svg = glyph.svg().replace(
        "currentColor",
        &format!("#{:02x}{:02x}{:02x}", color.r(), color.g(), color.b()),
    );
    let button = match emphasis {
        Emphasis::Primary => MaterialIconButton::filled(""),
        Emphasis::Secondary => MaterialIconButton::filled_tonal(""),
        _ => MaterialIconButton::standard(""),
    };
    let response = ui.add(button.size(TOUCH).container(true).enabled(enabled));
    // Material3's SVG path rasterizes at logical size. Use egui's DPI-aware image
    // loader for the glyph while retaining the Material3 control and state layers.
    let uri = format!(
        "bytes://ubuzima/lucide-{glyph:?}-{:02x}{:02x}{:02x}.svg",
        color.r(),
        color.g(),
        color.b()
    );
    egui::Image::from_bytes(uri, svg.into_bytes()).paint_at(
        ui,
        egui::Rect::from_center_size(response.rect.center(), egui::Vec2::splat(21.)),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, &label));
    response.on_hover_text(label)
}

/// A single, consistently styled navigation surface instead of nested cards and buttons.
pub fn navigation_row(
    ui: &mut egui::Ui,
    glyph: Icon,
    title: &str,
    subtitle: &str,
    width: f32,
) -> egui::Response {
    let response = ui.add(
        MaterialButton::outlined("")
            .small()
            .corner_radius(12)
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(1., Color32::from_rgb(220, 230, 235)))
            .min_size(egui::vec2(width, 68.)),
    );
    let rect = response.rect;
    let svg = glyph.svg().replace("currentColor", "#007f86");
    egui::Image::from_bytes(
        format!("bytes://ubuzima/nav-{glyph:?}.svg"),
        svg.into_bytes(),
    )
    .paint_at(
        ui,
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 26., rect.center().y),
            egui::Vec2::splat(22.),
        ),
    );
    for (text, size, y, color) in [
        (title, 16., rect.top() + 13., Color32::from_rgb(24, 51, 73)),
        (
            subtitle,
            12.,
            rect.top() + 37.,
            Color32::from_rgb(104, 126, 138),
        ),
    ] {
        let mut job = egui::text::LayoutJob::simple(
            text.to_string(),
            egui::FontId::proportional(size),
            color,
            width - 82.,
        );
        job.wrap.max_rows = 1;
        job.wrap.overflow_character = Some('\u{2026}');
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        ui.painter()
            .galley(egui::pos2(rect.left() + 48., y), galley, color);
    }
    let arrow = include_str!("../../../assets/icons/lucide/chevron-right.svg")
        .replace("currentColor", "#6b8390");
    egui::Image::from_bytes("bytes://ubuzima/nav-chevron.svg", arrow.into_bytes()).paint_at(
        ui,
        egui::Rect::from_center_size(
            egui::pos2(rect.right() - 18., rect.center().y),
            egui::Vec2::splat(18.),
        ),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub const INK: Color32 = Color32::from_rgb(24, 51, 73);
pub const TEAL: Color32 = Color32::from_rgb(0, 127, 134);
pub const BG: Color32 = Color32::from_rgb(244, 248, 251);
pub const MUTED: Color32 = Color32::from_rgb(104, 126, 138);
pub const BORDER: Color32 = Color32::from_rgb(220, 230, 235);
pub const TOUCH: f32 = 44.;
pub fn install(ctx: &egui::Context) -> Result<(), Box<dyn std::error::Error>> {
    egui_extras::install_image_loaders(ctx);
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".into(),
        egui::FontData::from_static(include_bytes!("../../../assets/fonts/Inter.ttf")).into(),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".into());
    ctx.set_fonts(fonts);
    egui_material3::theme::load_theme_from_json_str(include_str!("../../../assets/theme.json"))?;
    egui_material3::theme::set_theme_mode(egui_material3::theme::ThemeMode::Light);
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.override_text_color = Some(INK);
    style.visuals.panel_fill = BG;
    style.spacing.item_spacing = egui::Vec2::new(6., 8.);
    style.spacing.interact_size = egui::Vec2::new(44., 44.);
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(16.));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(15.));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::proportional(24.));
    ctx.set_style(style);
    Ok(())
}
