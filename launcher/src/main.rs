#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod network;
mod ftp_client;
mod extractor;
mod config;
mod option_manager;

use eframe::egui;
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::mpsc::{self, Receiver, Sender};
use config::LauncherConfig;

enum AppState {
    Loading,
    Checking,
    UpToDate,
    Downloading { progress: f32, current_file: String },
    Extracting { current_file: String },
    ReadyToLaunch,
    Error(String),
}

// Messages sent from the background worker to the UI
enum WorkerMsg {
    UpdateState(AppState),
    ConfigUpdated(u16),
}

struct LauncherApp {
    state: AppState,
    pub config: LauncherConfig,
    show_options: bool,
    rx: Receiver<WorkerMsg>,
    #[allow(dead_code)]
    tx: Sender<WorkerMsg>,
    #[allow(dead_code)]
    rt: Arc<Runtime>,
}

impl LauncherApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        
        let config = LauncherConfig::load("config.yaml")
            .unwrap_or_else(|_| LauncherConfig {
                server: config::ServerConfig { host: "127.0.0.1".into(), port: 15100, ftp_path: "/".into() },
                client: config::ClientConfig { version: 1534 },
                launcher: Default::default(),
                options: Default::default(),
            });

        let rt = Arc::new(Runtime::new().unwrap());
        let (tx, rx) = mpsc::channel(10);
        
        // Start background workflow
        let tx_clone = tx.clone();
        let config_clone = config.clone();
        
        rt.spawn(async move {
            let _ = tx_clone.send(WorkerMsg::UpdateState(AppState::Checking)).await;
            
            // Check version via TCP
            let server = &config_clone.server;
            let current_ver = config_clone.client.version;
            
            match network::check_version(&server.host, server.port, current_ver).await {
                Ok(latest_version) => {
                    if latest_version > current_ver {
                        // We need to patch
                        for v in (current_ver + 1)..=latest_version {
                            let patch_name = format!("patch{}.zip", v);
                            
                            // Download
                            let _ = tx_clone.send(WorkerMsg::UpdateState(AppState::Downloading { 
                                progress: 0.0, 
                                current_file: patch_name.clone() 
                            })).await;
                            
                            if let Err(e) = ftp_client::download_patch(&server.host, &server.ftp_path, &patch_name, ".").await {
                                let _ = tx_clone.send(WorkerMsg::UpdateState(AppState::Error(e))).await;
                                return;
                            }
                            
                            // Extract
                            let _ = tx_clone.send(WorkerMsg::UpdateState(AppState::Extracting { 
                                current_file: patch_name.clone() 
                            })).await;
                            
                            if let Err(e) = extractor::extract_patch(&format!("./{}", patch_name), ".") {
                                let _ = tx_clone.send(WorkerMsg::UpdateState(AppState::Error(e))).await;
                                return;
                            }
                            
                            let _ = tx_clone.send(WorkerMsg::ConfigUpdated(v)).await;
                        }
                    }
                    let _ = tx_clone.send(WorkerMsg::UpdateState(AppState::UpToDate)).await;
                }
                Err(e) => {
                    // Allowed to launch if private server is down
                    let _ = tx_clone.send(WorkerMsg::UpdateState(AppState::Error(format!("Network Error: {}", e)))).await;
                }
            }
        });

        Self {
            state: AppState::Loading,
            config,
            show_options: false,
            rx,
            tx,
            rt,
        }
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Process background messages
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                WorkerMsg::UpdateState(new_state) => {
                    if let AppState::Error(ref e) = new_state {
                        println!("Launcher Error: {}", e);
                    }
                    self.state = new_state;
                }
                WorkerMsg::ConfigUpdated(new_version) => {
                    self.config.client.version = new_version;
                }
            }
        }

        #[allow(deprecated)]
        egui::CentralPanel::default()
            .frame(egui::Frame::default().inner_margin(0.0))
            .show(ctx, |ui| {
            
            // Render background image exactly matching the original window size
            let bg_image = egui::Image::new(egui::include_image!("../assets/temuko-1.png"))
                .maintain_aspect_ratio(false);
            
            let rect = ui.max_rect();
            ui.put(rect, bg_image);

            // --- Absolute Positioning based on original ko-mfc-launcher-main ---
            
            // Version Label: x=10, y=10
            ui.put(egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(100.0, 20.0)), |ui: &mut egui::Ui| {
                ui.label(egui::RichText::new(format!("v{}", self.config.client.version))
                    .color(egui::Color32::WHITE)
                    .size(12.0));
                ui.label("")
            });
            
            // Options Button: x=23, y=649, w=107, h=29
            ui.put(egui::Rect::from_min_size(egui::pos2(23.0, 649.0), egui::vec2(107.0, 29.0)), |ui: &mut egui::Ui| {
                if ui.add_sized([107.0, 29.0], egui::Button::new(egui::RichText::new("Option").size(14.0))).clicked() {
                    self.show_options = true;
                }
                ui.label("") // Dummy return to satisfy ui.put expecting a Response
            });
            
            // Homepage Button: x=139, y=649, w=107, h=29
            ui.put(egui::Rect::from_min_size(egui::pos2(139.0, 649.0), egui::vec2(107.0, 29.0)), |ui: &mut egui::Ui| {
                if ui.add_sized([107.0, 29.0], egui::Button::new(egui::RichText::new("Homepage").size(14.0))).clicked() {
                    let url = self.config.launcher.homepage.clone()
                        .unwrap_or_else(|| "https://knightonline.com".to_string());
                    #[cfg(target_os = "windows")]
                    let _ = std::process::Command::new("cmd").args(["/C", "start", &url]).spawn();
                    #[cfg(target_os = "macos")]
                    let _ = std::process::Command::new("open").arg(&url).spawn();
                    #[cfg(target_os = "linux")]
                    let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
                }
                ui.label("")
            });
            
            // Close Button (if needed, though window frame handles it): x=648, y=175, w=33, h=33
            
            // Status Label: x=248, y=649, w=250, h=29
            ui.put(egui::Rect::from_min_size(egui::pos2(248.0, 649.0), egui::vec2(250.0, 29.0)), |ui: &mut egui::Ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    match &self.state {
                        AppState::Loading => { ui.label(egui::RichText::new("Loading...").color(egui::Color32::WHITE)); }
                        AppState::Checking => { ui.label(egui::RichText::new("Checking for updates...").color(egui::Color32::WHITE)); }
                        AppState::UpToDate => { ui.label(egui::RichText::new("Update completed.").color(egui::Color32::WHITE)); }
                        AppState::Downloading { current_file, .. } => { ui.label(egui::RichText::new(format!("Downloading {}", current_file)).color(egui::Color32::WHITE)); }
                        AppState::Extracting { current_file } => { ui.label(egui::RichText::new(format!("Extracting {}", current_file)).color(egui::Color32::WHITE)); }
                        AppState::ReadyToLaunch => { ui.label(egui::RichText::new("Game starting...").color(egui::Color32::WHITE)); }
                        AppState::Error(e) => { 
                            let short_msg = if e.contains("FTP") {
                                "Patch Server Offline."
                            } else if e.contains("TCP") {
                                "Login Server Offline."
                            } else {
                                "Update Failed."
                            };
                            ui.add(egui::Label::new(
                                egui::RichText::new(short_msg).color(egui::Color32::from_rgb(255, 100, 100)).size(13.0)
                            ).truncate())
                            .on_hover_text(e);
                        }
                    }
                });
                ui.label("") // Satisfy expected Response return
            });

            // Progress Bar: x=25, y=691, w=471, h=17
            ui.put(egui::Rect::from_min_size(egui::pos2(25.0, 691.0), egui::vec2(471.0, 17.0)), |ui: &mut egui::Ui| {
                let progress = match &self.state {
                    AppState::Downloading { progress, .. } => *progress,
                    AppState::UpToDate | AppState::ReadyToLaunch => 1.0,
                    _ => 0.0,
                };
                ui.add_sized([471.0, 17.0], egui::ProgressBar::new(progress).show_percentage());
                ui.label("")
            });

            // Start Button: x=518, y=638, w=149, h=45
            ui.put(egui::Rect::from_min_size(egui::pos2(518.0, 638.0), egui::vec2(149.0, 45.0)), |ui: &mut egui::Ui| {
                let is_ready = matches!(self.state, AppState::UpToDate | AppState::Error(_)); // Allow launch on error like original
                
                let btn_color = if is_ready { egui::Color32::from_rgb(200, 50, 50) } else { egui::Color32::from_black_alpha(100) };
                
                let btn = egui::Button::new(egui::RichText::new("START").size(24.0).strong().color(egui::Color32::WHITE))
                    .fill(btn_color)
                    .min_size(egui::vec2(149.0, 45.0));
                    
                if ui.add_enabled(is_ready, btn).clicked() && is_ready {
                    self.state = AppState::ReadyToLaunch;
                    
                    // Always generate Option.ini before starting the game
                    option_manager::save_to_ini(&self.config.options, "./Option.ini");
                    
                    #[cfg(target_os = "windows")]
                    let exe_path = "./anticheat-stub.exe";
                    #[cfg(not(target_os = "windows"))]
                    let exe_path = "./anticheat-stub";
                    
                    if let Err(e) = std::process::Command::new(exe_path)
                        .arg("--game-executable")
                        .arg("./KnightOnline")
                        .spawn() {
                        self.state = AppState::Error(format!("Launch error: {}", e));
                    }
                }
                ui.label("")
            });

        // --- Animated Slide-out Options Panel ---
        let t = ctx.animate_bool_with_time(egui::Id::new("options_anim"), self.show_options, 0.6);
        if t > 0.0 {
            // Dim rest of the window
            ui.painter().rect_filled(
                ui.max_rect(),
                0.0,
                egui::Color32::from_black_alpha((60.0 * t) as u8),
            );

            let panel_width = 285.0; // Reduced to 3/4 of 380.0
            let offset_x = egui::lerp(-panel_width..=0.0, t);
            
            let panel_rect = egui::Rect::from_min_size(
                egui::pos2(offset_x, 0.0),
                egui::vec2(panel_width, 720.0)
            );
            
            ui.painter().rect_filled(
                panel_rect,
                0.0,
                egui::Color32::from_black_alpha(100),
            );

            let mut content_rect = panel_rect;
            content_rect.min += egui::vec2(20.0, 30.0);
            content_rect.max -= egui::vec2(20.0, 30.0);
            
            let gold_color = egui::Color32::from_rgb(218, 165, 32);

            ui.allocate_ui_at_rect(content_rect, |ui| {
                ui.style_mut().visuals.override_text_color = Some(egui::Color32::from_gray(230));
                ui.heading(egui::RichText::new("GAME OPTIONS").size(24.0).strong().color(gold_color));
                ui.add_space(30.0);

                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.group(|ui| {
                        ui.label(egui::RichText::new("Graphics & Screen Mode").strong().color(gold_color));
                        ui.add_space(5.0);
                        let mut use_shadow = self.config.options.use_shadow != 0;
                        ui.checkbox(&mut use_shadow, "Use Shadows");
                        self.config.options.use_shadow = if use_shadow { 1 } else { 0 };

                        let mut window_mode = self.config.options.window_mode != 0;
                        ui.checkbox(&mut window_mode, "Window Mode");
                        self.config.options.window_mode = if window_mode { 1 } else { 0 };

                        let mut show_weapon_eff = self.config.options.effect_visible != 0;
                        ui.checkbox(&mut show_weapon_eff, "Show Weapon Effects");
                        self.config.options.effect_visible = if show_weapon_eff { 1 } else { 0 };
                    });
                    ui.add_space(15.0);

                    ui.group(|ui| {
                        ui.label(egui::RichText::new("Sound Settings").strong().color(gold_color));
                        ui.add_space(5.0);
                        let mut bgm = self.config.options.sound_bgm != 0;
                        ui.checkbox(&mut bgm, "Background Music");
                        self.config.options.sound_bgm = if bgm { 1 } else { 0 };

                        let mut sfx = self.config.options.sound_effect != 0;
                        ui.checkbox(&mut sfx, "Sound Effects");
                        self.config.options.sound_effect = if sfx { 1 } else { 0 };
                        
                        ui.add_space(5.0);
                        ui.label("Sound Distance");
                        ui.add(egui::Slider::new(&mut self.config.options.sound_dist, 20..=48));
                    });
                    ui.add_space(15.0);

                    ui.group(|ui| {
                        ui.label(egui::RichText::new("Resolution & Depth").strong().color(gold_color));
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            ui.label("Width: ");
                            ui.add(egui::DragValue::new(&mut self.config.options.view_width).speed(10));
                            ui.label("Height: ");
                            ui.add(egui::DragValue::new(&mut self.config.options.view_height).speed(10));
                        });
                        ui.add_space(5.0);
                        ui.horizontal(|ui| {
                            ui.label("Color Depth: ");
                            ui.selectable_value(&mut self.config.options.view_color_depth, 16, "16 Bit");
                            ui.selectable_value(&mut self.config.options.view_color_depth, 32, "32 Bit");
                        });
                    });
                    ui.add_space(15.0);
                    
                    ui.group(|ui| {
                        ui.label(egui::RichText::new("Visibility & Effects").strong().color(gold_color));
                        ui.add_space(5.0);
                        ui.label("Viewing Distance");
                        ui.add(egui::Slider::new(&mut self.config.options.view_dist, 256..=512));
                        
                        ui.add_space(5.0);
                        ui.label("Effect Count");
                        ui.add(egui::Slider::new(&mut self.config.options.effect_count, 1000..=2000));
                    });
                    ui.add_space(30.0);

                    ui.horizontal(|ui| {
                        if ui.button(egui::RichText::new("Save Changes").strong().color(gold_color)).clicked() {
                            let _ = self.config.save("config.yaml");
                            self.show_options = false;
                        }
                        if ui.button("Cancel").clicked() {
                            if let Ok(c) = LauncherConfig::load("config.yaml") {
                                self.config.options = c.options;
                            }
                            self.show_options = false;
                        }
                    });
                });
            });
        }
        
        }); // End of CentralPanel

        ctx.request_repaint();
    }

    fn ui(&mut self, _ui: &mut egui::Ui, _frame: &mut eframe::Frame) {}
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([683.0, 720.0]) // Original dimensions
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "OpenKO Launcher",
        options,
        Box::new(|cc| Ok(Box::new(LauncherApp::new(cc)))),
    )
}
