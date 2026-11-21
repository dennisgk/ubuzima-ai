use eframe::egui::{self, Color32, RichText, Vec2};
use egui_material3::{MaterialButton, MaterialInput, MaterialProgress, MaterialSwitch};
pub mod audio;
pub mod design;
#[cfg(not(target_os = "ios"))]
mod gpu;
#[cfg(windows)]
pub mod piper;
mod records_context;
#[cfg(windows)]
pub mod speech_checks;
#[cfg(windows)]
pub mod voice;
use design::{BG, Emphasis, INK, Icon, MUTED, TEAL};
use std::{collections::BTreeMap, path::PathBuf, sync::mpsc};
use ubuzima_core::*;

const DEFAULT_IMAGE_CLASSIFIER: &str = "RevelaCap/clinical-skin-condition-v1";
#[cfg(target_os = "ios")]
unsafe extern "C" {
    fn ubuzima_keyboard_height() -> f32;
    fn ubuzima_safe_top() -> f32;
    fn ubuzima_safe_bottom() -> f32;
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Route {
    AI,
    Messages,
    Data,
    Profile,
    Chat(usize),
    Forms,
    Form(usize),
    Review(usize),
    Images,
    Image(usize),
    Diagnostics,
}
impl Route {
    fn root(self) -> Self {
        match self {
            Self::Chat(_) => Self::AI,
            Self::Forms | Self::Form(_) | Self::Review(_) | Self::Images | Self::Image(_) => {
                Self::Data
            }
            Self::Diagnostics => Self::Profile,
            x => x,
        }
    }
}
pub struct App {
    pub state: State,
    store: Store,
    pub route: Route,
    menu: bool,
    drawer: bool,
    image_info: bool,
    draft: String,
    notice: String,
    notice_seen: String,
    notice_since: Option<std::time::Instant>,
    catalog: [BTreeMap<String, String>; 3],
    confirm: Option<String>,
    rename: String,
    pub capture: Option<PathBuf>,
    frames: usize,
    captured: bool,
    pub keyboard: bool,
    pub safe: bool,
    pub initial_scroll: Option<f32>,
    receiver: Option<mpsc::Receiver<Result<serde_json::Value, String>>>,
    stream_receiver: Option<mpsc::Receiver<String>>,
    stream_message: Option<usize>,
    job_language: Option<Language>,
    job_image: Option<usize>,
    job_chat: Option<usize>,
    job_translation: Option<(usize, usize, String)>,
    job_speech: bool,
    show_original: bool,
    active_chat: Option<usize>,
    pending_image: Option<String>,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
    last_saved: String,
    model_choice: usize,
    diddoe_variant: usize,
    models: Vec<serde_json::Value>,
    #[cfg(windows)]
    recording: Option<(voice::Recorder, VoiceTarget)>,
    job_transcription: Option<VoiceTarget>,
}
#[derive(Clone, PartialEq)]
enum VoiceTarget {
    Chat(String),
    Form(String, usize),
}
fn card(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(Color32::WHITE)
        .corner_radius(14)
        .stroke(egui::Stroke::new(1., Color32::from_rgb(222, 233, 240)))
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui);
        });
    ui.add_space(8.);
}
fn button(ui: &mut egui::Ui, text: impl Into<String>) -> bool {
    let width = ui.available_width();
    ui.add(
        MaterialButton::outlined(text.into())
            .small()
            .corner_radius(10)
            .stroke(egui::Stroke::new(1., Color32::from_rgb(140, 193, 198)))
            .min_size(Vec2::new(width, 44.))
            .wrap(),
    )
    .clicked()
}
fn small(ui: &mut egui::Ui, text: impl Into<String>) -> bool {
    ui.add(
        MaterialButton::outlined(text.into())
            .small()
            .corner_radius(8)
            .min_size(Vec2::new(44., 44.))
            .wrap(),
    )
    .clicked()
}
fn action_icon(ui: &mut egui::Ui, glyph: Icon, label: impl Into<String>) -> bool {
    design::icon(ui, glyph, label, Emphasis::Quiet, true).clicked()
}
fn primary_button(ui: &mut egui::Ui, text: impl Into<String>) -> bool {
    let width = ui.available_width();
    ui.add(
        MaterialButton::filled(RichText::new(text.into()).color(Color32::WHITE))
            .text_color(Color32::WHITE)
            .small()
            .corner_radius(10)
            .min_size(Vec2::new(width, 44.))
            .wrap(),
    )
    .clicked()
}
impl App {
    pub fn set_language_code(&mut self, code: &str) {
        self.state.language = match code {
            "fr" => Language::French,
            "rw" => Language::Kinyarwanda,
            _ => Language::English,
        };
    }
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        root: PathBuf,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let app = Self::from_context(&cc.egui_ctx, root)?;
        native::warm_llm();
        Ok(app)
    }
    fn from_context(
        ctx: &egui::Context,
        root: PathBuf,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        design::install(ctx)?;
        let store = Store::open(&root)?;
        let mut state = store.load()?;
        if !state.chats.iter().any(|c| c.demo) {
            state.chats.push(Conversation {
                id: "demo-chw".into(),
                title: "Aline Mukamana — Community Health Worker (Demo)".into(),
                title_pending: false,
                demo: true,
                messages: vec![Message::new(
                    "demo",
                    "Demo / simulated CHW; no actual health worker is receiving or responding.",
                )],
            });
        }
        let catalogs = [
            include_str!("../../../assets/en.json"),
            include_str!("../../../assets/fr.json"),
            include_str!("../../../assets/rw.json"),
        ]
        .map(|j| serde_json::from_str(j).unwrap());
        let models: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../../model-manifests/models.json"))?;
        let model_choice = models
            .iter()
            .position(|m| m["id"] == DEFAULT_IMAGE_CLASSIFIER)
            .expect("Default image classifier is in the model manifest");
        Ok(Self {
            state,
            store,
            route: Route::AI,
            menu: false,
            drawer: false,
            image_info: false,
            draft: String::new(),
            notice: String::new(),
            notice_seen: String::new(),
            notice_since: None,
            catalog: catalogs,
            confirm: None,
            rename: String::new(),
            capture: None,
            frames: 0,
            captured: false,
            keyboard: false,
            safe: false,
            initial_scroll: None,
            receiver: None,
            stream_receiver: None,
            stream_message: None,
            job_language: None,
            job_image: None,
            job_chat: None,
            job_translation: None,
            job_speech: false,
            show_original: false,
            active_chat: None,
            pending_image: None,
            cancel: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            last_saved: String::new(),
            model_choice,
            diddoe_variant: 0,
            models,
            #[cfg(windows)]
            recording: None,
            job_transcription: None,
        })
    }
    fn t(&self, key: &str) -> String {
        let i = match self.state.language {
            Language::English => 0,
            Language::French => 1,
            Language::Kinyarwanda => 2,
        };
        self.catalog[i]
            .get(key)
            .cloned()
            .unwrap_or_else(|| key.into())
    }
    fn persist(&mut self) {
        let serialized = serde_json::to_string(&self.state).unwrap_or_default();
        if serialized == self.last_saved {
            return;
        }
        match self.store.save(&self.state) {
            Ok(()) => self.last_saved = serialized,
            Err(e) => self.notice = format!("Storage error: {e}"),
        }
    }
    pub fn fixture(&mut self, name: &str) {
        match name {
            "processed" | "pending" => {
                let image =
                    image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(224, 224, |x, y| {
                        image::Rgb([x as u8, y as u8, 128])
                    }));
                let mut png = std::io::Cursor::new(Vec::new());
                if image.write_to(&mut png, image::ImageFormat::Png).is_ok()
                    && let Ok((path, hash)) = self.store.import_bytes(png.get_ref(), "png")
                {
                    let model = "RevelaCap/clinical-skin-condition-v1";
                    let output = if name == "processed" {
                        self.store
                            .resolve_media(&path)
                            .ok()
                            .and_then(|p| crate::native::classify(model, &p).ok())
                    } else {
                        None
                    };
                    let status = if output.is_some() {
                        "Actual native output on synthetic RGB fixture; not a patient photo"
                    } else {
                        "Uploaded synthetic RGB fixture; no inference output"
                    };
                    self.state.images.push(Analysis {
                        id: format!("fixture-{}", now()),
                        path,
                        hash,
                        model: model.into(),
                        output,
                        status: status.into(),
                        timestamp: now(),
                    });
                    self.route = Route::Image(self.state.images.len() - 1);
                }
            }
            "menu" => self.menu = true,
            "data" => self.route = Route::Data,
            "profile" => self.route = Route::Profile,
            "messages" => self.route = Route::Messages,
            "diagnostics" => self.route = Route::Diagnostics,
            "forms" => self.route = Route::Forms,
            "images" => self.route = Route::Images,
            "form" | "severity" | "last" | "review" => {
                self.state.forms.push(Form::new());
                let i = self.state.forms.len() - 1;
                self.route = if name == "review" {
                    Route::Review(i)
                } else {
                    Route::Form(i)
                };
                if name == "severity" {
                    self.state.forms[i].answers[7] = "0".into();
                }
            }
            "chat" | "drawer" | "error" => {
                self.state.chats.push(Conversation::new());
                let i = self.state.chats.len() - 1;
                self.state.chats[i].messages.push(Message::new(
                    "user",
                    "Synthetic layout test: I would like to keep a symptom journal.",
                ));
                self.route = Route::Chat(i);
                if let Ok(bytes) = std::fs::read("reports/qwen_smoke.json")
                    && let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes)
                    && let Some(text) = v["results"][0]["result"]["text"].as_str()
                {
                    self.state.chats[i].messages[0].text =
                        "Synthetic test: In one sentence, explain what a symptom journal records."
                            .into();
                    self.state.chats[i]
                        .messages
                        .push(Message::new("assistant", text));
                }
                self.drawer = name == "drawer";
                if name == "error" {
                    self.notice = self.t("unavailable");
                }
            }
            "chw" => {
                let mut f = Form::new();
                f.answers[0] = "Synthetic demonstration record".into();
                let id = f.id.clone();
                self.state.forms.push(f);
                let i = self.state.chats.iter().position(|c| c.demo).unwrap();
                let mut message = Message::new(
                    "user",
                    "OPQRSTAA + Image Appendix · synthetic layout example · 1 / 11 · 0 images · LOCAL DEMO",
                );
                message.form = Some(id);
                self.state.chats[i].messages.push(message);
                self.route = Route::Chat(self.state.chats.iter().position(|c| c.demo).unwrap())
            }
            _ => {}
        }
    }
    fn new_chat(&mut self) {
        self.state.chats.push(Conversation::new());
        self.route = Route::Chat(self.state.chats.len() - 1);
        self.draft.clear();
        self.persist();
    }
    fn new_form(&mut self) {
        self.state.forms.insert(0, Form::new());
        self.route = Route::Form(0);
        self.persist();
    }
    fn shell(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header")
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(8, 4)),
            )
            .show(ctx, |ui| {
                if self.safe {
                    ui.add_space(51.);
                }
                #[cfg(target_os = "ios")]
                unsafe {
                    ui.add_space(ubuzima_safe_top());
                }
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Image::new(egui::include_image!("../../../assets/logo.svg"))
                            .fit_to_exact_size(Vec2::splat(28.)),
                    );
                    ui.label(RichText::new("UbuzimaAI").size(20.).strong().color(INK));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let r = design::icon(ui, Icon::Menu, "Navigation", Emphasis::Quiet, true);
                        if r.clicked() {
                            self.menu = !self.menu;
                        }
                        let mut open = self.menu;
                        egui::Popup::from_response(&r)
                            .open_bool(&mut open)
                            .align(egui::RectAlign::BOTTOM_END)
                            .width(200.)
                            .frame(
                                egui::Frame::popup(ui.style())
                                    .corner_radius(16)
                                    .inner_margin(8),
                            )
                            .show(|ui| {
                                ui.set_width(184.);
                                for (key, route) in [
                                    ("AI", Route::AI),
                                    ("Messages", Route::Messages),
                                    ("Data", Route::Data),
                                    ("Profile", Route::Profile),
                                ] {
                                    let item = if self.route.root() == route {
                                        MaterialButton::filled_tonal(self.t(key))
                                    } else {
                                        MaterialButton::text(self.t(key))
                                    };
                                    if ui.add(item.min_size(Vec2::new(184., 48.))).clicked() {
                                        self.route = route;
                                        self.drawer = false;
                                        ui.close();
                                    }
                                }
                            });
                        self.menu = open;
                    });
                });
            });
        if !matches!(
            self.route,
            Route::AI | Route::Messages | Route::Data | Route::Profile
        ) {
            egui::TopBottomPanel::top("subheader")
                .show_separator_line(false)
                .frame(
                    egui::Frame::new()
                        .fill(BG)
                        .inner_margin(egui::Margin::symmetric(4, 0)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if action_icon(ui, Icon::Back, self.t("back")) {
                            self.route = match self.route {
                                Route::Form(_) | Route::Review(_) => Route::Forms,
                                Route::Image(_) => Route::Images,
                                x => x.root(),
                            };
                        }
                        let title = match self.route {
                            Route::Chat(i) => {
                                if self.state.chats[i].demo {
                                    "CHW · Demo".into()
                                } else {
                                    self.state.chats[i]
                                        .title
                                        .trim_end_matches(" (fallback)")
                                        .to_string()
                                }
                            }
                            Route::Form(_) | Route::Review(_) => self.t("form"),
                            Route::Forms => self.t("forms"),
                            Route::Images | Route::Image(_) => self.t("images"),
                            _ => self.t("advanced"),
                        };
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(6.);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(title)
                                        .size(14.)
                                        .color(Color32::from_rgb(89, 112, 129)),
                                )
                                .truncate(),
                            );
                        });
                    });
                });
        }
        #[cfg(target_os = "ios")]
        unsafe {
            let k = ubuzima_keyboard_height().max(ubuzima_safe_bottom());
            if k > 0. {
                egui::TopBottomPanel::bottom("ios_system_insets")
                    .exact_height(k)
                    .show(ctx, |_| {});
            }
        }
        if self.keyboard {
            egui::TopBottomPanel::bottom("keyboard")
                .exact_height(280.)
                .show(ctx, |ui| {
                    ui.centered_and_justified(|ui| {
                        ui.label("Keyboard simulation · 280 logical points");
                    });
                });
        }
        if self.safe {
            egui::TopBottomPanel::bottom("home")
                .exact_height(34.)
                .show(ctx, |_| {});
        }
    }
    fn composer(&mut self, ctx: &egui::Context, i: usize) -> egui::Rect {
        egui::TopBottomPanel::bottom("composer")
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(8, 6)),
            )
            .show(ctx, |ui| {
                let hint = self.t("draft");
                if self.pending_image.is_some() {
                    ui.horizontal(|ui| {
                        ui.label("Image attached");
                        if action_icon(ui, Icon::Close, "Dismiss") {
                            self.pending_image = None;
                        }
                    });
                }
                let mut send = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    if design::icon(
                        ui,
                        Icon::Image,
                        "Image analysis",
                        Emphasis::Quiet,
                        self.receiver.is_none(),
                    )
                    .clicked()
                    {
                        self.route = Route::Images;
                    }
                    let width = (ui.available_width() - 96.).max(80.);
                    egui::Frame::new()
                        .fill(BG)
                        .corner_radius(14)
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut self.draft)
                                    .desired_rows(1)
                                    .margin(egui::Margin::ZERO)
                                    .desired_width((width - 20.).max(60.))
                                    .frame(false)
                                    .hint_text(hint)
                                    .char_limit(8000),
                            );
                        });
                    self.microphone(ui, VoiceTarget::Chat(self.state.chats[i].id.clone()));
                    if self.receiver.is_some() {
                        if design::icon(
                            ui,
                            Icon::Stop,
                            "Stop generation",
                            Emphasis::Secondary,
                            true,
                        )
                        .clicked()
                        {
                            self.cancel.store(true, std::sync::atomic::Ordering::SeqCst);
                            let _ = crate::native::play_wav(None);
                        }
                    } else {
                        send = design::icon(
                            ui,
                            Icon::Send,
                            self.t("send"),
                            Emphasis::Primary,
                            !self.draft.trim().is_empty() && !self.is_recording(),
                        )
                        .clicked();
                    }
                });
                if (send || (ui.input(|i| i.key_pressed(egui::Key::Enter) && i.modifiers.command)))
                    && self.receiver.is_none()
                    && !self.is_recording()
                    && !self.draft.trim().is_empty()
                {
                    let input = std::mem::take(&mut self.draft);
                    let demo = self.state.chats[i].demo;
                    if self.state.chats[i].messages.is_empty() && self.state.chats[i].title_pending
                    {
                        self.state.chats[i].title = input.chars().take(28).collect::<String>();
                    }
                    self.state.chats[i]
                        .messages
                        .push(Message::new("user", input.clone()));
                    if let Some(path) = self.pending_image.take() {
                        self.state.chats[i]
                            .messages
                            .last_mut()
                            .unwrap()
                            .images
                            .push(path);
                    }
                    self.state.chats[i]
                        .messages
                        .last_mut()
                        .unwrap()
                        .source_language = self.state.language;
                    if demo {
                        self.state.chats[i]
                            .messages
                            .push(DemoTransport.reply(&input));
                    } else {
                        self.start_chat(i);
                    }
                    self.persist();
                }
                ui.min_rect()
            })
            .inner
    }
    fn chat(&mut self, ui: &mut egui::Ui, i: usize) {
        let demo = self.state.chats[i].demo;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            let response =
                design::icon(ui, Icon::History, self.t("history"), Emphasis::Quiet, true);
            if response.clicked() {
                self.drawer = !self.drawer;
            }
            let mut open = self.drawer;
            egui::Popup::from_response(&response)
                .open_bool(&mut open)
                .width((ui.ctx().content_rect().width() - 24.).min(320.))
                .frame(
                    egui::Frame::popup(ui.style())
                        .corner_radius(14)
                        .inner_margin(8),
                )
                .show(|ui| {
                    ui.set_width((ui.ctx().content_rect().width() - 40.).min(304.));
                    ui.strong(self.t("history"));
                    egui::ScrollArea::vertical()
                        .max_height(320.)
                        .show(ui, |ui| {
                            for j in 0..self.state.chats.len() {
                                if !self.state.chats[j].demo
                                    && button(ui, self.state.chats[j].title.clone())
                                {
                                    self.route = Route::Chat(j);
                                    ui.close();
                                }
                            }
                        });
                    if button(ui, self.t("new")) {
                        self.new_chat();
                        ui.close();
                    }
                });
            self.drawer = open;
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !demo
                    && design::icon(
                        ui,
                        Icon::Delete,
                        self.t("delete"),
                        Emphasis::Destructive,
                        true,
                    )
                    .clicked()
                {
                    self.confirm = Some(format!("chat:{i}"));
                }
                if !demo && action_icon(ui, Icon::Edit, self.t("rename")) {
                    self.rename = self.state.chats[i].title.clone();
                    self.confirm = Some(format!("rename:{i}"));
                }
                if action_icon(ui, Icon::Share, self.t("share")) {
                    self.confirm = Some(format!("share:{i}"));
                }
            });
        });
        if demo {
            ui.label(
                RichText::new(self.t("demo"))
                    .size(12.)
                    .color(Color32::from_rgb(133, 83, 8)),
            );
        }
        for (message_index, message) in self.state.chats[i].messages.clone().into_iter().enumerate()
        {
            let user = message.role == "user";
            let width = ui.available_width();
            ui.with_layout(egui::Layout::top_down(if user { egui::Align::Max } else { egui::Align::Min }), |ui| {
                egui::Frame::new().fill(if user { Color32::from_rgb(222,242,242) } else { Color32::WHITE })
                    .inner_margin(10).corner_radius(14).show(ui, |ui| {
                    ui.set_width((if user { width * 0.90 } else { width }) - 20.);
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.label(RichText::new(if user { "You" } else if message.role == "demo" { "CHW \u{00b7} DEMO" } else { "Ubuzima AI" }).size(11.).color(TEAL));
                    let translated = message.translations.get(self.state.language.code());
                    let visible = if self.show_original { &message.text } else { translated.unwrap_or(&message.text) };
                    ui.label(visible);
                    for relative in &message.images {
                        if let Ok(path) = self.store.resolve_media(relative) {
                            ui.add(egui::Image::from_uri(format!("file://{}",path.display())).max_width(ui.available_width()).max_height(180.).corner_radius(8));
                        }
                    }
                    if translated.is_some() { ui.label(RichText::new("Automatic translation").size(10.).color(MUTED)); }
                    if let Some(id) = &message.form && button(ui, "OPQRSTAA + Image Appendix") && let Some(j) = self.state.forms.iter().position(|f| &f.id == id) { self.route = Route::Review(j); }
                    for suggestion in &message.actions {
                        let clicked = if suggestion.action == Action::UrgentNotice {
                            ui.add(MaterialButton::filled(RichText::new("Urgent Notice").color(Color32::WHITE))
                                .fill(Color32::from_rgb(167,54,54)).text_color(Color32::WHITE)
                                .small().corner_radius(10).min_size(Vec2::new(ui.available_width(),44.)).wrap()).clicked()
                        } else { primary_button(ui,suggestion.label.clone()) };
                        if clicked {
                            match suggestion.action {
                                Action::OpenForm=>{if let Some(j)=suggestion.record_id.as_ref().and_then(|id|self.state.forms.iter().position(|f|&f.id==id)){self.route=Route::Form(j);}else{self.new_form();}},
                                Action::OpenImageAnalysis=>self.route=Route::Images,
                                Action::OpenMessages|Action::UrgentNotice=>self.route=Route::Messages,
                                Action::OpenRecord=>{if let Some(id)=&suggestion.record_id {
                                    if let Some(j)=self.state.forms.iter().position(|f|&f.id==id){self.route=Route::Review(j);}else if let Some(j)=self.state.images.iter().position(|f|&f.id==id){self.route=Route::Image(j);}else{self.route=Route::Data;}
                                }else{self.route=Route::Data;}},
                                Action::ShareWithCHW=>{},
                            }
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.;
                        let time = display_time(&message.timestamp);
                        ui.label(RichText::new(time.get(11..16).unwrap_or(&time)).size(10.).color(Color32::from_rgb(110,130,143))).on_hover_text(&time);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if translated.is_some() && action_icon(ui, Icon::Eye, if self.show_original { "Show translation" } else { "Show original" }) { self.show_original = !self.show_original; }
                            if design::icon(ui, Icon::Translate, "Translate message", Emphasis::Quiet, self.receiver.is_none()).clicked() { self.start_translation(i, message_index); }
                            if design::icon(ui, Icon::Speak, "Read aloud", Emphasis::Quiet, self.receiver.is_none()).clicked() {
                                if translated.is_some() || message.source_language == self.state.language { self.start_speech(visible.clone()); } else { self.notice = "Translate this message before speaking it in the selected language.".into(); }
                            }
                            if action_icon(ui, Icon::Copy, "Copy message") { ui.ctx().copy_text(visible.clone()); self.notice = "Copied to clipboard".into(); }
                        });
                    });
                    });
                });
            });
            ui.add_space(8.);
        }
        ui.add_space(4.);
    }
    fn form(&mut self, ui: &mut egui::Ui, i: usize, review: bool) {
        ui.heading(self.t("form"));
        let count = self.state.forms[i].answered_count();
        ui.label(
            RichText::new(format!("{count} {}", self.t("progress")))
                .size(12.)
                .color(TEAL),
        );
        ui.add(
            MaterialProgress::linear()
                .value(count as f32 / 11.)
                .width(ui.available_width())
                .height(6.)
                .active_color(TEAL),
        );
        ui.add_space(14.);
        for (section, (key, qs)) in [
            ("onset", vec![0, 1]),
            ("triggers", vec![2, 3]),
            ("quality", vec![4]),
            ("location", vec![5, 6]),
            ("severity", vec![7]),
            ("timing", vec![8]),
            ("other", vec![9]),
            ("anything", vec![10]),
        ]
        .iter()
        .enumerate()
        {
            card(ui, |ui| {
                ui.label(
                    RichText::new(format!("{:02} / 08", section + 1))
                        .color(TEAL)
                        .size(12.),
                );
                ui.label(RichText::new(self.t(key)).strong().size(18.));
                ui.add_space(4.);
                for &q in qs {
                    ui.push_id(q, |ui| {
                        ui.label(RichText::new(self.t(&format!("q{q}"))).strong());
                        let help = self.t(&format!("h{q}"));
                        if help != format!("h{q}") {
                            ui.label(
                                RichText::new(help)
                                    .size(14.)
                                    .color(Color32::from_rgb(89, 112, 129)),
                            );
                        }
                        if review {
                            let a = &self.state.forms[i].answers[q];
                            ui.label(if a.is_empty() {
                                "—".into()
                            } else {
                                self.t(a)
                            });
                        } else {
                            let options = match q {
                                1 => vec!["today", "days", "weeks", "longer"],
                                6 => vec!["yes", "no", "unsure"],
                                8 => vec!["constant", "intermittent", "worsening", "improving"],
                                _ => vec![],
                            };
                            if q == 7 {
                                ui.horizontal_wrapped(|ui| {
                                    for v in 0..=10 {
                                        let label = v.to_string();
                                        if ui
                                            .add(
                                                MaterialButton::outlined(&label)
                                                    .small()
                                                    .corner_radius(10)
                                                    .selected(
                                                        self.state.forms[i].answers[q] == label,
                                                    )
                                                    .fill(
                                                        if self.state.forms[i].answers[q] == label {
                                                            Color32::from_rgb(194, 235, 237)
                                                        } else {
                                                            Color32::WHITE
                                                        },
                                                    )
                                                    .stroke(egui::Stroke::new(
                                                        if self.state.forms[i].answers[q] == label {
                                                            2.
                                                        } else {
                                                            1.
                                                        },
                                                        if self.state.forms[i].answers[q] == label {
                                                            TEAL
                                                        } else {
                                                            Color32::from_rgb(194, 213, 223)
                                                        },
                                                    ))
                                                    .min_size(Vec2::splat(44.)),
                                            )
                                            .clicked()
                                        {
                                            self.state.forms[i].answers[q] = label;
                                        }
                                    }
                                });
                            } else if !options.is_empty() {
                                for value in options {
                                    let label = self.t(value);
                                    if ui
                                        .add(
                                            MaterialButton::outlined(label)
                                                .small()
                                                .corner_radius(10)
                                                .selected(self.state.forms[i].answers[q] == value)
                                                .fill(if self.state.forms[i].answers[q] == value {
                                                    egui::Color32::from_rgb(194, 235, 237)
                                                } else {
                                                    egui::Color32::WHITE
                                                })
                                                .min_size(Vec2::new(ui.available_width(), 44.))
                                                .wrap(),
                                        )
                                        .clicked()
                                    {
                                        self.state.forms[i].answers[q] = value.into();
                                    }
                                }
                            } else {
                                ui.add(
                                    MaterialInput::outlined(&mut self.state.forms[i].answers[q])
                                        .max_length(16000),
                                );
                            }
                            ui.horizontal(|ui| {
                                self.microphone(
                                    ui,
                                    VoiceTarget::Form(self.state.forms[i].id.clone(), q),
                                );
                                if action_icon(ui, Icon::Speak, "Read aloud") {
                                    self.start_speech(self.t(&format!("q{q}")));
                                }
                                if action_icon(ui, Icon::Close, self.t("skip")) {
                                    self.state.forms[i].answers[q].clear();
                                }
                            });
                        }
                    });
                    ui.add_space(10.);
                }
            });
        }
        if primary_button(ui, self.t(if review { "save" } else { "review" })) {
            if review {
                self.state.forms[i].finalized = true;
                self.state.forms[i].updated = now();
                self.notice = self.t("saved");
                self.route = Route::Forms;
            } else {
                self.route = Route::Review(i);
            }
            self.persist();
        }
        if review {
            ui.horizontal(|ui| {
                if action_icon(ui, Icon::Download, self.t("export")) {
                    self.export();
                }
                if action_icon(ui, Icon::Share, self.t("share")) {
                    self.confirm = Some("shareform".into());
                }
                if design::icon(
                    ui,
                    Icon::Delete,
                    self.t("delete"),
                    Emphasis::Destructive,
                    true,
                )
                .clicked()
                {
                    self.confirm = Some(format!("form:{i}"));
                }
            });
        }
    }
    fn export(&mut self) {
        self.notice = match self.store.export(&self.state) {
            Ok(p) => format!("{}: {}", self.t("saved"), p.display()),
            Err(e) => e.to_string(),
        };
    }
    fn upload(&mut self) {
        if self.receiver.is_some() || self.is_recording() {
            self.notice = "Finish the current operation first.".into();
            return;
        }
        #[cfg(not(target_os = "ios"))]
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Image", &["png", "jpg", "jpeg"])
            .pick_file()
        {
            let result = (|| -> Result<Analysis, Box<dyn std::error::Error>> {
                let meta = std::fs::metadata(&path)?;
                if meta.len() > 25 * 1024 * 1024 {
                    return Err("Image exceeds 25 MB".into());
                }
                let reader = image::ImageReader::open(path)?.with_guessed_format()?;
                let mut limits = image::Limits::default();
                limits.max_image_width = Some(8192);
                limits.max_image_height = Some(8192);
                let mut reader = reader;
                reader.limits(limits);
                let im = reader.decode()?.to_rgb8();
                let mut buf = std::io::Cursor::new(Vec::new());
                image::DynamicImage::ImageRgb8(im).write_to(&mut buf, image::ImageFormat::Png)?;
                let (relative, hash) = self.store.import_bytes(buf.get_ref(), "png")?;
                Ok(Analysis {
                    id: format!("image-{}", now()),
                    path: relative,
                    hash,
                    model: DEFAULT_IMAGE_CLASSIFIER.into(),
                    output: None,
                    status: self.t("pending"),
                    timestamp: now(),
                })
            })();
            match result {
                Ok(a) => {
                    self.state.images.insert(0, a);
                    self.route = Route::Image(0);
                    self.persist();
                    self.start_auto_image(0);
                }
                Err(e) => self.notice = e.to_string(),
            }
        }
        #[cfg(target_os = "ios")]
        {
            self.notice = "Photo import bridge pending device verification".into();
        }
    }
    fn content(&mut self, ui: &mut egui::Ui) {
        match self.route {
            Route::AI => {
                ui.heading(self.t("AI"));
                if primary_button(ui, self.t("new")) {
                    self.new_chat();
                }
                ui.add_space(12.);
                for i in 0..self.state.chats.len() {
                    let chat = &self.state.chats[i];
                    if !chat.demo {
                        let preview = chat
                            .messages
                            .last()
                            .map(|m| m.text.as_str())
                            .unwrap_or("Start a conversation");
                        if design::navigation_row(
                            ui,
                            Icon::Messages,
                            &chat.title,
                            preview,
                            ui.available_width(),
                        )
                        .clicked()
                        {
                            self.route = Route::Chat(i);
                        }
                    }
                }
            }
            Route::Messages => {
                ui.heading(self.t("Messages"));
                ui.label(self.t("demo"));
                ui.add_space(16.);
                for i in 0..self.state.chats.len() {
                    let chat = &self.state.chats[i];
                    if chat.demo
                        && design::navigation_row(
                            ui,
                            Icon::Messages,
                            &chat.title,
                            "Local demo - no health worker receives messages",
                            ui.available_width(),
                        )
                        .clicked()
                    {
                        self.route = Route::Chat(i);
                    }
                }
            }
            Route::Chat(i) => self.chat(ui, i),
            Route::Data => {
                ui.heading(self.t("Data"));
                ui.add_space(12.);
                ui.horizontal(|ui| {
                    let width = ui.available_width() - 52.;
                    if design::navigation_row(
                        ui,
                        Icon::Form,
                        &self.t("forms"),
                        &format!("{} {}", self.state.forms.len(), self.t("saved")),
                        width,
                    )
                    .clicked()
                    {
                        self.route = Route::Forms;
                    }
                    if design::icon(ui, Icon::Add, self.t("form"), Emphasis::Secondary, true)
                        .clicked()
                    {
                        self.new_form();
                    }
                });
                ui.add_space(4.);
                ui.horizontal(|ui| {
                    let width = ui.available_width() - 52.;
                    if design::navigation_row(
                        ui,
                        Icon::Image,
                        &self.t("images"),
                        &format!("{} {}", self.state.images.len(), self.t("saved")),
                        width,
                    )
                    .clicked()
                    {
                        self.route = Route::Images;
                    }
                    if design::icon(ui, Icon::Image, self.t("upload"), Emphasis::Secondary, true)
                        .clicked()
                    {
                        self.upload();
                    }
                });
            }
            Route::Forms => {
                ui.heading(self.t("forms"));
                if primary_button(ui, self.t("form")) {
                    self.new_form();
                }
                if self.state.forms.is_empty() {
                    ui.label(self.t("empty"));
                }
                for i in 0..self.state.forms.len() {
                    let f = &self.state.forms[i];
                    let title = display_time(&f.updated);
                    let summary = format!(
                        "{} / 11 - {}",
                        f.answered_count(),
                        if f.finalized { "Saved" } else { "Draft" }
                    );
                    if design::navigation_row(
                        ui,
                        Icon::Form,
                        &title,
                        &summary,
                        ui.available_width(),
                    )
                    .clicked()
                    {
                        self.route = Route::Form(i);
                    }
                }
            }
            Route::Form(i) => self.form(ui, i, false),
            Route::Review(i) => self.form(ui, i, true),
            Route::Images => {
                ui.heading(self.t("images"));
                if primary_button(ui, self.t("upload")) {
                    self.upload();
                }
                for i in 0..self.state.images.len() {
                    if button(ui, display_time(&self.state.images[i].timestamp)) {
                        self.route = Route::Image(i);
                    }
                }
                if self.state.images.is_empty() {
                    ui.label(self.t("empty"));
                }
            }
            Route::Image(i) => {
                let a = self.state.images[i].clone();
                if let Ok(p) = self.store.resolve_media(&a.path) {
                    ui.add(
                        egui::Image::from_uri(format!("file://{}", p.display()))
                            .max_width(ui.available_width())
                            .max_height(260.),
                    );
                }
                if a.output.is_none() {
                    ui.label(&a.status);
                    if self.job_image == Some(i) {
                        ui.add(MaterialProgress::circular().size(Vec2::splat(24.)));
                    }
                }
                if let Some(output) = &a.output {
                    card(ui, |ui| {
                        ui.strong(
                            output["result"]["native_top_class"]
                                .as_str()
                                .or_else(|| output["result"]["top_class"].as_str())
                                .unwrap_or(if output["result"]["stage1"].is_object() {
                                    "Pressure injury assessment"
                                } else {
                                    "Image observations"
                                }),
                        );
                        if let Some(scores) = output["result"]["native_scores"]
                            .as_object()
                            .or_else(|| output["result"]["scores"].as_object())
                        {
                            for (label, value) in scores {
                                if let Some(p) = value.as_f64() {
                                    ui.label(format!(
                                        "{} · {:.1}%",
                                        label.replace('_', " "),
                                        p * 100.
                                    ));
                                    ui.add(
                                        MaterialProgress::linear()
                                            .value(p as f32)
                                            .width(ui.available_width())
                                            .height(8.)
                                            .active_color(TEAL),
                                    );
                                }
                            }
                        }
                        if let Some(probability) =
                            output["result"]["stage1"]["pressure_sore_probability"].as_f64()
                        {
                            ui.label(format!("Pressure injury: {:.1}%", probability * 100.));
                            ui.add(
                                MaterialProgress::linear()
                                    .value(probability as f32)
                                    .width(ui.available_width())
                                    .height(8.)
                                    .active_color(TEAL),
                            );
                            if let Some(stage) = output["result"]["stage2"]["top_stage"].as_str() {
                                ui.label(format!("Stage {stage}"));
                            }
                        }
                        if let Some(advice) = output["result"]["preliminary_advice"]
                            .as_str()
                            .filter(|s| !s.trim().is_empty())
                        {
                            ui.label(advice);
                            ui.add_space(8.);
                        }
                        if let Some(uncertainties) = output["result"]["uncertainties"].as_array() {
                            for text in uncertainties.iter().filter_map(|v| v.as_str()) {
                                ui.label(text);
                            }
                        }
                        if let Some(findings) = output["result"]["visible_findings"].as_array() {
                            for finding in findings {
                                if let Some(text) = finding["description"].as_str() {
                                    ui.label(text);
                                } else if let Some(text) = finding["finding"].as_str() {
                                    ui.label(text);
                                }
                            }
                        } else if output["result"].is_null()
                            && let Some(text) = output["raw_generation"].as_str()
                        {
                            ui.label(text);
                        }
                    });
                }
                let more = ui
                    .horizontal(|ui| {
                        let more = design::icon(ui, Icon::More, "More info", Emphasis::Quiet, true);
                        if action_icon(ui, Icon::Download, self.t("export")) {
                            self.export();
                        }
                        if design::icon(
                            ui,
                            Icon::Delete,
                            self.t("delete"),
                            Emphasis::Destructive,
                            true,
                        )
                        .clicked()
                        {
                            self.confirm = Some(format!("image:{i}"));
                        }
                        more
                    })
                    .inner;
                if more.clicked() {
                    self.image_info = !self.image_info;
                }
                let mut open = self.image_info;
                egui::Popup::from_response(&more)
                    .kind(egui::PopupKind::Menu)
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                    .open_bool(&mut open)
                    .align(egui::RectAlign::BOTTOM_END)
                    .width((ui.ctx().content_rect().width() - 32.).min(420.))
                    .show(|ui| {
                        ui.set_width((ui.ctx().content_rect().width() - 56.).min(396.));
                        egui::ScrollArea::vertical()
                            .max_height(380.)
                            .show(ui, |ui| {
                                ui.label(&a.model);
                                if let Some(output) = &a.output {
                                    if let Some(reason) = output["routing"]["reason"].as_str() {
                                        ui.label(reason);
                                    }
                                    ui.label(format!(
                                        "{:.3} s",
                                        output["timing"]["inference_seconds"]
                                            .as_f64()
                                            .unwrap_or(0.)
                                    ));
                                    egui::CollapsingHeader::new("Details").show(ui, |ui| {
                                        ui.label(
                                            serde_json::to_string_pretty(output)
                                                .unwrap_or_default(),
                                        );
                                    });
                                }
                                egui::ComboBox::from_id_salt("model")
                                    .selected_text(
                                        self.models[self.model_choice]["id"]
                                            .as_str()
                                            .unwrap_or("Unknown"),
                                    )
                                    .width(ui.available_width() - 12.)
                                    .wrap_mode(egui::TextWrapMode::Truncate)
                                    .show_ui(ui, |ui| {
                                        let installed = native::installed_image_models();
                                        for (j, m) in self.models.iter().enumerate() {
                                            if !installed.iter().any(|id| m["id"] == *id) {
                                                continue;
                                            }
                                            ui.selectable_value(
                                                &mut self.model_choice,
                                                j,
                                                m["id"].as_str().unwrap_or("Unknown"),
                                            );
                                        }
                                    });
                                if self.models[self.model_choice]["id"]
                                    == "diddoe/skin-lesion-classifiers"
                                {
                                    egui::ComboBox::from_id_salt("diddoe-checkpoint")
                                        .selected_text(if self.diddoe_variant == 0 {
                                            "Custom CNN v1"
                                        } else {
                                            "Custom CNN v2"
                                        })
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut self.diddoe_variant,
                                                0,
                                                "Custom CNN v1",
                                            );
                                            ui.selectable_value(
                                                &mut self.diddoe_variant,
                                                1,
                                                "Custom CNN v2",
                                            );
                                        });
                                }
                                if primary_button(ui, self.t("run")) {
                                    self.start_image(i);
                                    ui.close();
                                }
                            });
                    });
                self.image_info = open;
            }
            Route::Profile => {
                ui.heading(self.t("Profile"));
                card(ui, |ui| {
                    ui.label(RichText::new("Test User").size(24.).strong());
                });
                card(ui, |ui| {
                    ui.strong(self.t("language"));
                    let mut lang = self.state.language;
                    for (v, label) in [
                        (Language::English, "English"),
                        (Language::French, "Français"),
                        (Language::Kinyarwanda, "Kinyarwanda"),
                    ] {
                        if ui
                            .add(
                                MaterialButton::outlined(label)
                                    .small()
                                    .corner_radius(10)
                                    .selected(lang == v)
                                    .fill(if lang == v {
                                        egui::Color32::from_rgb(194, 235, 237)
                                    } else {
                                        egui::Color32::WHITE
                                    })
                                    .min_size(Vec2::new(ui.available_width(), 48.)),
                            )
                            .clicked()
                        {
                            lang = v;
                        }
                    }
                    self.state.language = lang;
                });
                if button(ui, self.t("advanced")) {
                    self.route = Route::Diagnostics;
                }
                if button(ui, self.t("export")) {
                    self.export();
                }
            }
            Route::Diagnostics => {
                ui.heading(self.t("advanced"));
                ui.label("Native inference reports are separate from checkpoint download status. iOS verification pending.");
                ui.add(MaterialSwitch::new(&mut self.safe).text("Safe-area simulation"));
                ui.add(MaterialSwitch::new(&mut self.keyboard).text("Keyboard simulation"));
                for m in self.models.clone() {
                    card(ui, |ui| {
                        ui.strong(m["id"].as_str().unwrap_or(""));
                        ui.label(m["status"].as_str().unwrap_or("not installed"));
                        ui.label(format!("License: {}", m["license"]));
                        ui.label(format!("Revision: {}", m["revision"]));
                        ui.label(
                            m["native_status"]
                                .as_str()
                                .unwrap_or("Native integration pending"),
                        );
                        ui.label("iOS: not tested");
                    });
                }
            }
        }
    }
    fn start_chat(&mut self, i: usize) {
        if self.is_recording() {
            self.notice = "Stop recording first.".into();
            return;
        }
        if self.receiver.is_none() {
            self.cancel
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
        if self.receiver.is_some() {
            self.notice = "An inference job is already running. Draft saved.".into();
            return;
        }
        let last = self.state.chats[i].messages.last();
        let records =
            records_context::build(&self.state, last.map(|m| m.text.as_str()).unwrap_or(""));
        let input = serde_json::json!({"messages":self.state.chats[i].messages,"language":self.state.language.code(),"records_context":records,"tools_enabled":true});
        let generate_title = self.state.chats[i].title_pending
            && self.state.chats[i]
                .messages
                .iter()
                .filter(|m| m.role == "user")
                .count()
                >= 2;
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        self.job_chat = Some(i);
        let (stream_tx, stream_rx) = mpsc::channel();
        self.stream_receiver = Some(stream_rx);
        self.stream_message = None;
        self.job_language = Some(self.state.language);
        self.notice.clear();
        let cancel = self.cancel.clone();
        std::thread::spawn(move || {
            let mut result = crate::native::chat_stream(input.clone(), cancel.clone(), stream_tx);
            if generate_title && result.is_ok() && !cancel.load(std::sync::atomic::Ordering::SeqCst)
            {
                let mut title_input = input;
                title_input["image"] = serde_json::Value::Null;
                title_input["tools_enabled"] = serde_json::json!(false);
                title_input["records_context"] = serde_json::Value::Null;
                title_input["max_tokens"] = serde_json::json!(24);
                if let Some(messages) = title_input["messages"].as_array_mut() {
                    messages.push(serde_json::json!({"role":"user","text":"Give this conversation a short title of at most six words. Return only the title."}));
                }
                if let Ok(v) = crate::native::chat(title_input, cancel)
                    && let Some(title) = v["result"]["text"].as_str()
                    && !title.trim().is_empty()
                    && let Ok(output) = &mut result
                {
                    output["generated_title"] =
                        serde_json::json!(title.trim().chars().take(80).collect::<String>());
                }
            }
            let _ = tx.send(result);
        });
    }
    fn is_recording(&self) -> bool {
        #[cfg(windows)]
        {
            self.recording.is_some()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }
    fn microphone(&mut self, ui: &mut egui::Ui, target: VoiceTarget) {
        #[cfg(windows)]
        {
            let active = self.recording.as_ref().is_some_and(|(_, t)| *t == target);
            let enabled = self.receiver.is_none() && (!self.is_recording() || active);
            if design::icon(
                ui,
                if active { Icon::Stop } else { Icon::Mic },
                if active {
                    "Finish recording"
                } else {
                    "Record voice"
                },
                if active {
                    Emphasis::Secondary
                } else {
                    Emphasis::Quiet
                },
                enabled,
            )
            .clicked()
            {
                if active {
                    self.finish_recording();
                } else {
                    let _ = native::play_wav(None);
                    match voice::Recorder::start() {
                        Ok(recorder) => {
                            self.recording = Some((recorder, target));
                            self.notice.clear();
                        }
                        Err(error) => self.notice = error,
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            let _ = target;
            if action_icon(ui, Icon::Mic, "Record voice") {
                self.notice = "Microphone requires the native platform audio bridge".into();
            }
        }
    }
    #[cfg(windows)]
    fn finish_recording(&mut self) {
        let Some((recorder, target)) = self.recording.take() else {
            return;
        };
        let samples = match recorder.finish() {
            Ok(samples) => samples,
            Err(error) => {
                self.notice = error;
                return;
            }
        };
        let path = self.store.root.join("recording-draft.wav");
        let audio = audio::write_wav(&path, &samples, 16000)
            .and_then(|()| std::fs::read(path).map_err(|e| e.to_string()))
            .and_then(|bytes| {
                self.store
                    .import_bytes(&bytes, "wav")
                    .map(|(path, _)| path)
                    .map_err(|e| e.to_string())
            });
        let relative = match audio {
            Ok(path) => path,
            Err(error) => {
                self.notice = error;
                return;
            }
        };
        let language = match self.state.language {
            Language::English => "en",
            Language::French => "fr",
            Language::Kinyarwanda => "rw",
        };
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        self.job_transcription = Some(target);
        self.cancel
            .store(false, std::sync::atomic::Ordering::SeqCst);
        let cancel = self.cancel.clone();
        self.notice = "Transcribing…".into();
        std::thread::spawn(move || {
            let mut result = voice::transcribe(&samples, language, cancel);
            if let Ok(value) = &mut result {
                value["input_metadata"]["audio_file"] = serde_json::json!(relative);
            }
            let _ = tx.send(result);
        });
    }
    fn accept_dictation(&mut self, target: &VoiceTarget, text: &str) -> Result<(), String> {
        match target {
            VoiceTarget::Chat(id) => {
                let chat = self
                    .state
                    .chats
                    .iter()
                    .find(|c| &c.id == id)
                    .ok_or("Conversation no longer exists")?;
                if matches!(self.route,Route::Chat(i) if self.state.chats[i].id==*id) {
                    if !self.draft.is_empty() && !self.draft.ends_with(char::is_whitespace) {
                        self.draft.push(' ');
                    }
                    self.draft.push_str(text);
                } else {
                    let draft = self.state.drafts.entry(chat.id.clone()).or_default();
                    if !draft.is_empty() {
                        draft.push(' ');
                    }
                    draft.push_str(text);
                }
            }
            VoiceTarget::Form(id, q) => {
                let normalized = text
                    .trim_matches(|c: char| c.is_whitespace() || ".!?,".contains(c))
                    .to_lowercase();
                let choices = match q {
                    1 => vec!["today", "days", "weeks", "longer"],
                    6 => vec!["yes", "no", "unsure"],
                    8 => vec!["constant", "intermittent", "worsening", "improving"],
                    _ => vec![],
                };
                let value = if *q == 7 {
                    let words = [
                        ("zero", 0),
                        ("one", 1),
                        ("two", 2),
                        ("three", 3),
                        ("four", 4),
                        ("five", 5),
                        ("six", 6),
                        ("seven", 7),
                        ("eight", 8),
                        ("nine", 9),
                        ("ten", 10),
                        ("un", 1),
                        ("deux", 2),
                        ("trois", 3),
                        ("quatre", 4),
                        ("cinq", 5),
                        ("sept", 7),
                        ("huit", 8),
                        ("neuf", 9),
                        ("dix", 10),
                    ];
                    normalized
                        .split_whitespace()
                        .find_map(|w| w.parse::<u8>().ok().filter(|v| *v <= 10))
                        .or_else(|| {
                            words
                                .iter()
                                .find(|(w, _)| normalized == *w)
                                .map(|(_, n)| *n)
                        })
                        .ok_or("Choose a severity from 0 to 10")?
                        .to_string()
                } else if !choices.is_empty() {
                    choices
                        .into_iter()
                        .find(|key| normalized == *key || normalized == self.t(key).to_lowercase())
                        .ok_or("Choose an option for this answer")?
                        .to_string()
                } else {
                    text.chars().take(16000).collect()
                };
                let form = self
                    .state
                    .forms
                    .iter_mut()
                    .find(|f| &f.id == id)
                    .ok_or("Form no longer exists")?;
                form.answers[*q] = value;
                form.updated = now();
            }
        }
        Ok(())
    }
    fn start_auto_image(&mut self, i: usize) {
        if self.receiver.is_some() || self.is_recording() {
            return;
        }
        self.model_choice = self
            .models
            .iter()
            .position(|m| m["id"] == DEFAULT_IMAGE_CLASSIFIER)
            .expect("Default image classifier is in the model manifest");
        self.start_image(i);
    }
    fn start_image(&mut self, i: usize) {
        if self.is_recording() {
            self.notice = "Stop recording first.".into();
            return;
        }
        if self.receiver.is_none() {
            self.cancel
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
        if self.receiver.is_some() {
            return;
        }
        let model = self.models[self.model_choice]["id"]
            .as_str()
            .unwrap()
            .to_string();
        self.state.images[i].model = model.clone();
        self.state.images[i].output = None;
        self.state.images[i].status = "Loading native model…".into();
        let path = match self.store.resolve_media(&self.state.images[i].path) {
            Ok(p) => p,
            Err(e) => {
                self.notice = e;
                return;
            }
        };
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        self.job_image = Some(i);
        let variant = if self.diddoe_variant == 0 {
            "diddoe-v1"
        } else {
            "diddoe-v2"
        };
        let records = records_context::build(&self.state, "image symptoms care advice");
        let cancel = self.cancel.clone();
        std::thread::spawn(move || {
            let _ = tx.send(crate::native::classify_with_context(
                &model, &path, variant, cancel, records,
            ));
        });
    }
    fn start_translation(&mut self, i: usize, j: usize) {
        if self.is_recording() {
            self.notice = "Stop recording first.".into();
            return;
        }
        if self.receiver.is_none() {
            self.cancel
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
        if self.receiver.is_some() {
            self.notice = "An inference job is already running.".into();
            return;
        }
        let message = &self.state.chats[i].messages[j];
        let source = message.source_language.code().to_string();
        let target = self.state.language.code().to_string();
        if source == target {
            self.notice="Original already uses the selected language. Change language in Profile to translate.".into();
            return;
        }
        let text = message.text.clone();
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        self.job_translation = Some((i, j, target.clone()));
        let cancel = self.cancel.clone();
        self.notice = "Loading NLLB locally…".into();
        std::thread::spawn(move || {
            let _ = tx.send(crate::native::translate(&text, &source, &target, cancel));
        });
    }
    fn start_speech(&mut self, text: String) {
        if self.is_recording() {
            self.notice = "Stop recording first.".into();
            return;
        }
        if self.receiver.is_none() {
            self.cancel
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
        if self.receiver.is_some() {
            self.notice = "An inference job is already running.".into();
            return;
        }
        let output = self.store.root.join("speech-draft.wav");
        let cancel = self.cancel.clone();
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        self.job_speech = true;
        self.notice.clear();
        let language = match self.state.language {
            Language::English => "en",
            Language::French => "fr",
            Language::Kinyarwanda => "rw",
        };
        std::thread::spawn(move || {
            let _ = tx.send(crate::native::synthesize_language(
                &text, language, &output, cancel,
            ));
        });
    }
    fn confirmation(&mut self, ctx: &egui::Context) {
        if self.receiver.is_some() {
            self.confirm = None;
            return;
        }
        let Some(action) = self.confirm.clone() else {
            return;
        };
        egui::Window::new(self.t("confirm"))
            .collapsible(false).resizable(false).default_width(280.)
            .anchor(egui::Align2::CENTER_CENTER,Vec2::ZERO)
            .show(ctx,|ui| {
                ui.set_max_width(280.);
                ui.label(if action.starts_with("share"){self.t("confirm_share")}else{self.t("confirm")});
                if action.starts_with("rename:") {ui.add(MaterialInput::outlined(&mut self.rename).max_length(80));}
                if primary_button(ui,self.t("confirm")) {
                    if let Some((kind,index))=action.split_once(':') {
                        if let Ok(i)=index.parse::<usize>() {
                            match kind {
                                "chat" if i<self.state.chats.len()=>{self.state.chats.remove(i);self.route=Route::AI;self.active_chat=None;},
                                "form" if i<self.state.forms.len()=>{self.state.forms.remove(i);self.route=Route::Forms;},
                                "image" if i<self.state.images.len()=>{self.state.images.remove(i);self.route=Route::Images;},
                                "rename" if i<self.state.chats.len()=>{self.state.chats[i].title=self.rename.chars().take(80).collect();self.state.chats[i].title_pending=false;},
                                "share" if i<self.state.chats.len()=> {
                                    if let Some(f)=self.state.forms.first() {
                                        let mut m=Message::new("user",format!("OPQRSTAA + Image Appendix · {} / 11 · {} images · LOCAL DEMO",f.answered_count(),self.state.images.len()));
                                        m.form=Some(f.id.clone());self.state.chats[i].messages.push(m);
                                    } else {self.notice=self.t("empty");}
                                },
                                _=>self.notice="Record no longer available".into()
                            }
                        }
                    } else if action=="shareform" && let Route::Review(j)=self.route {
                        let f=&self.state.forms[j];
                        let mut m=Message::new("user",format!("OPQRSTAA + Image Appendix · {} / 11 · LOCAL DEMO",f.answered_count()));m.form=Some(f.id.clone());
                        if let Some(i)=self.state.chats.iter().position(|c|c.demo){self.state.chats[i].messages.push(m);self.route=Route::Chat(i);}
                    }
                    self.confirm=None;self.persist();
                }
                if small(ui,self.t("cancel")) {self.confirm=None;}
            });
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.frames += 1;
        if self.notice != self.notice_seen {
            self.notice_seen = self.notice.clone();
            self.notice_since = Some(std::time::Instant::now());
        }
        if self.notice == "Copied to clipboard"
            && self
                .notice_since
                .is_some_and(|t| t.elapsed().as_secs_f32() > 2.)
        {
            self.notice.clear();
        }
        let current = if let Route::Chat(i) = self.route {
            Some(i)
        } else {
            None
        };
        if current != self.active_chat {
            if let Some(i) = self.active_chat
                && let Some(c) = self.state.chats.get(i)
            {
                self.state.drafts.insert(c.id.clone(), self.draft.clone());
            }
            self.draft = current
                .and_then(|i| self.state.drafts.get(&self.state.chats[i].id).cloned())
                .unwrap_or_default();
            self.active_chat = current;
        }
        if let Some(stream) = &self.stream_receiver
            && let Some(text) = stream.try_iter().last()
            && let Some(i) = self.job_chat
        {
            let index = if let Some(index) = self.stream_message {
                index
            } else {
                let mut message = Message::new("assistant", "");
                message.source_language = self.job_language.unwrap_or(self.state.language);
                self.state.chats[i].messages.push(message);
                let index = self.state.chats[i].messages.len() - 1;
                self.stream_message = Some(index);
                index
            };
            self.state.chats[i].messages[index].text = text;
        }
        if let Some(rx) = &self.receiver {
            let response = rx.try_recv();
            if matches!(&response, Err(mpsc::TryRecvError::Disconnected)) {
                self.notice="Native worker stopped unexpectedly. Your local data is preserved; retry the job.".into();
                self.receiver = None;
                self.stream_receiver = None;
                self.stream_message = None;
                self.job_language = None;
                self.job_image = None;
                self.job_chat = None;
                self.job_translation = None;
                self.job_speech = false;
                self.job_transcription = None;
            }
            if let Ok(result) = response {
                if let Some(i) = self.job_image.take() {
                    match &result {
                        Ok(v) => {
                            self.state.images[i].status.clear();
                            if let Some(model) = v["model"].as_str() {
                                self.state.images[i].model = model.to_string();
                                if let Some(index) =
                                    self.models.iter().position(|m| m["id"] == model)
                                {
                                    self.model_choice = index;
                                }
                            }
                            self.state.images[i].output = Some(v.clone());
                        }
                        Err(e) => {
                            self.state.images[i].status = format!("Unavailable: {e}");
                            self.notice = e.clone();
                        }
                    }
                }
                if let Some(i) = self.job_chat.take() {
                    match &result {
                        Ok(v) => {
                            let text = v["result"]["text"].as_str().unwrap_or("").to_string();
                            if let Some(index) = self.stream_message.take() {
                                self.state.chats[i].messages[index].text = text;
                            } else {
                                self.state.chats[i]
                                    .messages
                                    .push(Message::new("assistant", text));
                            }
                            self.state.chats[i]
                                .messages
                                .last_mut()
                                .unwrap()
                                .source_language = self.job_language.unwrap_or(self.state.language);
                            self.state.chats[i].messages.last_mut().unwrap().actions =
                                serde_json::from_value(v["result"]["actions"].clone())
                                    .unwrap_or_default();
                            if let Some(title) = v["generated_title"].as_str() {
                                self.state.chats[i].title = title.into();
                                self.state.chats[i].title_pending = false;
                            }
                            self.notice.clear();
                        }
                        Err(e) => self.notice = e.clone(),
                    }
                }
                self.stream_receiver = None;
                self.stream_message = None;
                self.job_language = None;
                if let Some((i, j, target)) = self.job_translation.take() {
                    match &result {
                        Ok(v) => {
                            if let Some(text) = v["result"]["translated_text"].as_str() {
                                self.state.chats[i].messages[j]
                                    .translations
                                    .insert(target, text.into());
                                self.notice.clear();
                            }
                        }
                        Err(e) => self.notice = e.clone(),
                    }
                }
                if let Some(target) = self.job_transcription.take() {
                    match &result {
                        Ok(value) => {
                            if let Some(text) = value["result"]["text"].as_str() {
                                self.notice = self
                                    .accept_dictation(&target, text)
                                    .err()
                                    .unwrap_or_default();
                                self.state.speech_results.push(value.clone());
                            }
                        }
                        Err(error) => self.notice = error.clone(),
                    }
                }
                if self.job_speech {
                    self.job_speech = false;
                    match result {
                        Ok(mut v) => {
                            let path = self.store.root.join("speech-draft.wav");
                            match std::fs::read(&path).map_err(|e| e.to_string()).and_then(
                                |bytes| {
                                    self.store
                                        .import_bytes(&bytes, "wav")
                                        .map_err(|e| e.to_string())
                                },
                            ) {
                                Ok((relative, _)) => {
                                    v["result"]["audio_file"] = serde_json::json!(&relative);
                                    self.state.speech_results.push(v);
                                    self.notice = match self
                                        .store
                                        .resolve_media(&relative)
                                        .and_then(|p| crate::native::play_wav(Some(&p)))
                                    {
                                        Ok(()) => self.t("saved"),
                                        Err(e) => e,
                                    };
                                }
                                Err(e) => self.notice = e,
                            }
                        }
                        Err(e) => self.notice = e,
                    }
                }
                self.receiver = None;
                self.persist();
            }
        }
        #[cfg(windows)]
        if self
            .recording
            .as_ref()
            .is_some_and(|(r, _)| r.elapsed() >= 120.)
        {
            self.finish_recording();
        }
        self.shell(ctx);
        if let Route::Image(i) = self.route
            && self.receiver.is_none()
            && !self.is_recording()
            && self.state.images[i].output.is_none()
            && !self.state.images[i].status.starts_with("Unavailable:")
        {
            self.start_auto_image(i);
        }
        if let Route::Chat(i) = self.route {
            self.composer(ctx, i);
        }
        #[cfg(windows)]
        if let Some((recording, _)) = &self.recording {
            let elapsed = recording.elapsed() as u32;
            egui::TopBottomPanel::bottom("recording-controls")
                .show_separator_line(false)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.colored_label(
                            Color32::from_rgb(180, 40, 40),
                            format!("{:02}:{:02}", elapsed / 60, elapsed % 60),
                        );
                        if design::icon(
                            ui,
                            Icon::Stop,
                            "Finish recording",
                            Emphasis::Secondary,
                            true,
                        )
                        .clicked()
                        {
                            self.finish_recording();
                        }
                        if action_icon(ui, Icon::Close, "Discard recording") {
                            self.recording = None;
                        }
                    });
                });
        }
        if let Some(relative) = self
            .state
            .speech_results
            .last()
            .and_then(|v| v["result"]["audio_file"].as_str())
            .map(str::to_string)
        {
            egui::TopBottomPanel::bottom("speech_playback").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if action_icon(ui, Icon::Play, "Replay speech") {
                        self.notice = match self
                            .store
                            .resolve_media(&relative)
                            .and_then(|p| crate::native::play_wav(Some(&p)))
                        {
                            Ok(()) => self.t("saved"),
                            Err(e) => e,
                        };
                    }
                    if action_icon(ui, Icon::Stop, "Stop audio") {
                        let _ = crate::native::play_wav(None);
                    }
                });
            });
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(8, 10)),
            )
            .show(ctx, |ui| {
                let mut scroll = egui::ScrollArea::vertical()
                    .id_salt(format!("{:?}", self.route))
                    .stick_to_bottom(matches!(self.route, Route::Chat(_)))
                    .auto_shrink([false, false]);
                if let Some(offset) = self.initial_scroll.take() {
                    scroll = scroll.vertical_scroll_offset(offset);
                }
                scroll.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    self.content(ui);
                });
            });
        if !self.notice.is_empty() {
            let offset = if matches!(self.route, Route::Chat(_)) {
                -76.
            } else {
                -16.
            };
            egui::Area::new(egui::Id::new("notice-toast"))
                .order(egui::Order::Foreground)
                .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0., offset))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .fill(Color32::from_rgb(255, 247, 229))
                        .corner_radius(12)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            let width = (ctx.content_rect().width() - 32.).min(420.);
                            ui.set_width(width - 16.);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.;
                                let text_width = width - 64.;
                                ui.allocate_ui_with_layout(
                                    Vec2::new(text_width, 0.),
                                    egui::Layout::top_down(egui::Align::Min),
                                    |ui| {
                                        ui.set_width(text_width);
                                        ui.add(
                                            egui::Label::new(RichText::new(&self.notice).size(13.))
                                                .wrap(),
                                        );
                                    },
                                );
                                if action_icon(ui, Icon::Close, "Dismiss notification") {
                                    self.notice.clear();
                                }
                            });
                        });
                });
        }
        self.confirmation(ctx);
        // Autosave only when the serialized state actually changes (SQLite write stays off idle frames).
        if let Some(i) = self.active_chat
            && let Some(c) = self.state.chats.get(i)
        {
            self.state.drafts.insert(c.id.clone(), self.draft.clone());
        }
        self.persist();
        if let Some(path) = &self.capture {
            if self.frames == 10 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            let events = ctx.input(|i| i.events.clone());
            for event in events {
                if let egui::Event::Screenshot { image, .. } = event {
                    let pixels: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
                    let result = image::save_buffer(
                        path,
                        &pixels,
                        image.size[0] as u32,
                        image.size[1] as u32,
                        image::ColorType::Rgba8,
                    );
                    if result.is_ok() {
                        let metadata = serde_json::json!({"points_per_pixel":1./ctx.pixels_per_point(),"pixels":image.size,"logical_viewport":[ctx.content_rect().width(),ctx.content_rect().height()],"route":format!("{:?}",self.route)});
                        let _ = std::fs::write(path.with_extension("json"), metadata.to_string());
                        self.captured = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(
            if self.capture.is_some() || self.receiver.is_some() {
                50
            } else {
                1000
            },
        ));
    }
    fn on_exit(&mut self) {
        self.persist();
    }
}
pub mod native;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_persistence_and_portrait_rendering() {
        let root = std::env::temp_dir().join(format!(
            "ubuzima-ui-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let ctx = egui::Context::default();
        let mut app = App::from_context(&ctx, root.clone()).unwrap();
        assert_eq!(app.state.forms.len(), 0);
        app.new_form();
        assert!(matches!(app.route, Route::Form(0)));
        assert_eq!(app.state.forms[0].answered_count(), 0);
        app.state.forms[0].answers[7] = "0".into();
        app.persist();
        app.new_chat();
        let Route::Chat(chat) = app.route else {
            panic!("new chat route")
        };
        app.state.chats[chat].title = "Synthetic saved chat".into();
        app.state.drafts.insert(
            app.state.chats[chat].id.clone(),
            "Unsent synthetic draft".into(),
        );
        app.set_language_code("fr");
        app.persist();
        for width in [320., 375., 393., 430.] {
            for route in [
                Route::AI,
                Route::Messages,
                Route::Data,
                Route::Profile,
                Route::Form(0),
                Route::Review(0),
                Route::Chat(chat),
                Route::Images,
            ] {
                app.route = route;
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            Vec2::new(width, 852.),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        app.shell(ctx);
                        if let Route::Chat(i) = app.route {
                            let bounds = app.composer(ctx, i);
                            assert!(
                                bounds.right() <= width + 0.5,
                                "composer overflow at {width}: {bounds:?}"
                            );
                        }
                        egui::CentralPanel::default().show(ctx, |ui| {
                            egui::ScrollArea::vertical().show(ui, |ui| app.content(ui));
                        });
                    },
                );
                assert!(!output.shapes.is_empty());
            }
        }
        app.route = Route::AI;
        let mut tops = vec![];
        for open in [false, true] {
            app.menu = open;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(393., 852.),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    app.shell(ctx);
                    tops.push(ctx.available_rect().top());
                },
            );
        }
        assert!(
            (tops[0] - tops[1]).abs() < 0.01,
            "Opening root menu shifted page layout"
        );
        app.menu = false;
        app.route = Route::Chat(chat);
        let mut bottoms = vec![];
        for open in [false, true] {
            app.drawer = open;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(393., 852.),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        app.chat(ui, chat);
                        bottoms.push(ui.min_rect().bottom());
                    });
                },
            );
        }
        assert!(
            (bottoms[0] - bottoms[1]).abs() < 0.01,
            "Opening history shifted conversation layout"
        );
        app.drawer = false;
        app.safe = true;
        app.keyboard = true;
        app.route = Route::Chat(chat);
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            app.shell(ctx);
            app.composer(ctx, chat);
        });
        app.persist();
        drop(app);
        let store = Store::open(&root).unwrap();
        let state = store.load().unwrap();
        assert_eq!(state.language, Language::French);
        assert_eq!(state.forms[0].answered_count(), 1);
        assert!(
            state
                .chats
                .iter()
                .any(|c| c.title == "Synthetic saved chat")
        );
        assert!(state.drafts.values().any(|d| d == "Unsent synthetic draft"));
        drop(store);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn localization_catalog_keys_match() {
        let catalogs: [BTreeMap<String, String>; 3] = [
            include_str!("../../../assets/en.json"),
            include_str!("../../../assets/fr.json"),
            include_str!("../../../assets/rw.json"),
        ]
        .map(|s| serde_json::from_str(s).unwrap());
        let keys: Vec<_> = catalogs[0].keys().collect();
        for catalog in &catalogs {
            assert_eq!(keys, catalog.keys().collect::<Vec<_>>());
            for i in 0..11 {
                assert!(!catalog[&format!("q{i}")].is_empty());
            }
            assert!(!catalog.contains_key("q11"));
        }
    }
    #[test]
    fn nested_roots() {
        assert_eq!(Route::Chat(2).root(), Route::AI);
        assert_eq!(Route::Review(1).root(), Route::Data);
        assert_eq!(Route::Diagnostics.root(), Route::Profile);
    }
}
