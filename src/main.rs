use eframe::egui;
use egui::{Color32, FontId, RichText, Stroke, Vec2};

const BG: Color32 = Color32::from_rgb(16, 17, 19);
const PANEL: Color32 = Color32::from_rgb(29, 31, 34);
const PANEL_2: Color32 = Color32::from_rgb(36, 39, 43);
const BORDER: Color32 = Color32::from_rgb(55, 59, 64);
const TEXT: Color32 = Color32::from_rgb(239, 241, 243);
const MUTED: Color32 = Color32::from_rgb(151, 157, 165);
const ACCENT: Color32 = Color32::from_rgb(45, 205, 125);
const VIDEO: Color32 = Color32::from_rgb(50, 126, 91);
const AUDIO: Color32 = Color32::from_rgb(91, 106, 177);

#[derive(Clone)]
struct Project {
    name: String,
    resolution: String,
}

#[derive(Clone)]
struct Clip {
    name: String,
    color: Color32,
    duration: f32,
}

struct MagoApp {
    project: Option<Project>,
    project_name: String,
    resolution: usize,
    show_new_project: bool,
    workspace: bool,
    active_tool: usize,
    active_media_tab: usize,
    selected_clip: usize,
    playhead: f32,
    zoom: f32,
    playing: bool,
    clips: Vec<Clip>,
    notice: Option<String>,
}

impl Default for MagoApp {
    fn default() -> Self {
        Self {
            project: None,
            project_name: "Meu projeto".to_owned(),
            resolution: 1,
            show_new_project: false,
            workspace: false,
            active_tool: 0,
            active_media_tab: 0,
            selected_clip: 0,
            playhead: 2.4,
            zoom: 1.0,
            playing: false,
            clips: vec![
                Clip { name: "Cena_01.mp4".into(), color: VIDEO, duration: 5.0 },
                Clip { name: "Cena_02.mp4".into(), color: Color32::from_rgb(62, 139, 105), duration: 4.0 },
                Clip { name: "Trilha sonora.mp3".into(), color: AUDIO, duration: 8.0 },
            ],
            notice: None,
        }
    }
}

impl MagoApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = BG;
        style.visuals.window_fill = PANEL;
        style.visuals.extreme_bg_color = Color32::from_rgb(12, 13, 15);
        style.visuals.faint_bg_color = PANEL;
        style.visuals.selection.bg_fill = Color32::from_rgb(25, 93, 64);
        style.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
        style.visuals.widgets.noninteractive.bg_fill = PANEL;
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        style.visuals.widgets.inactive.bg_fill = PANEL_2;
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, MUTED);
        style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(54, 59, 64);
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
        style.visuals.widgets.active.bg_fill = Color32::from_rgb(25, 93, 64);
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(10.0, 7.0);
        cc.egui_ctx.set_style(style);
        Self::default()
    }

    fn button(ui: &mut egui::Ui, label: &str) -> egui::Response {
        ui.add(egui::Button::new(RichText::new(label).color(TEXT))
            .fill(PANEL_2).stroke(Stroke::new(1.0, BORDER)).corner_radius(6.0))
    }

    fn accent_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
        ui.add(egui::Button::new(RichText::new(label).color(Color32::from_rgb(8, 24, 16)).strong())
            .fill(ACCENT).stroke(Stroke::NONE).corner_radius(6.0))
    }

    fn label(ui: &mut egui::Ui, text: &str) {
        ui.label(RichText::new(text).size(11.0).strong().color(MUTED));
    }

    fn create_project(&mut self) {
        let resolutions = ["1280 × 720", "1920 × 1080", "2560 × 1440", "3840 × 2160"];
        let name = self.project_name.trim();
        if name.is_empty() {
            self.notice = Some("Digite um nome para o projeto.".into());
            return;
        }
        self.project = Some(Project {
            name: name.to_owned(),
            resolution: resolutions[self.resolution].to_owned(),
        });
        self.workspace = true;
        self.show_new_project = false;
        self.notice = None;
    }

    fn show_project_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_new_project { return; }
        egui::Window::new("Novo projeto").collapsible(false).resizable(false)
            .default_width(350.0).show(ctx, |ui| {
                ui.label("Nome do projeto");
                ui.add(egui::TextEdit::singleline(&mut self.project_name)
                    .desired_width(f32::INFINITY));
                ui.add_space(8.0);
                ui.label("Resolução");
                egui::ComboBox::from_id_salt("resolution")
                    .selected_text(["720p HD", "1080p Full HD", "1440p QHD", "4K UHD"][self.resolution])
                    .width(ui.available_width()).show_ui(ui, |ui| {
                        for (i, name) in ["720p HD", "1080p Full HD", "1440p QHD", "4K UHD"].iter().enumerate() {
                            ui.selectable_value(&mut self.resolution, i, *name);
                        }
                    });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if Self::button(ui, "Cancelar").clicked() { self.show_new_project = false; }
                    if Self::accent_button(ui, "Criar e editar").clicked() { self.create_project(); }
                });
            });
    }

    fn media_library(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            for (i, tab) in ["Mídia", "Áudio", "Texto", "Stickers", "Efeitos", "Transições", "Filtros"].iter().enumerate() {
                let selected = self.active_media_tab == i;
                let color = if selected { ACCENT } else { MUTED };
                if ui.selectable_label(selected, RichText::new(*tab).size(11.0).color(color)).clicked() {
                    self.active_media_tab = i;
                }
            }
        });
        ui.separator();
        match self.active_media_tab {
            0 => {
                ui.horizontal(|ui| {
                    if Self::accent_button(ui, "＋ Importar").clicked() {
                        self.notice = Some("Importação real de arquivos será conectada ao motor de mídia na próxima etapa.".into());
                    }
                    let _ = Self::button(ui, "▦ Biblioteca");
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Biblioteca do projeto").strong().color(TEXT));
                ui.add_space(5.0);
                for (name, meta, color) in [
                    ("Cena_01.mp4", "Vídeo • 00:05", VIDEO),
                    ("Cena_02.mp4", "Vídeo • 00:04", Color32::from_rgb(62, 139, 105)),
                    ("Trilha sonora.mp3", "Áudio • 00:08", AUDIO),
                ] {
                    egui::Frame::new().fill(PANEL_2).corner_radius(6.0).inner_margin(6.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::new(54.0, 34.0), egui::Sense::hover());
                            ui.painter().rect_filled(r, 4.0, color);
                            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "▶", FontId::proportional(15.0), TEXT);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(name).size(11.0).color(TEXT));
                                ui.label(RichText::new(meta).size(10.0).color(MUTED));
                            });
                            if ui.small_button("＋").clicked() {
                                self.clips.push(Clip { name: name.into(), color, duration: 4.0 });
                            }
                        });
                    });
                }
            }
            _ => {
                ui.add_space(18.0);
                ui.label(RichText::new(format!("{}: biblioteca pronta para receber recursos.", ["", "Áudio", "Texto", "Stickers", "Efeitos", "Transições", "Filtros"][self.active_media_tab])).color(MUTED));
                ui.label(RichText::new("Os painéis já estão organizados; os pacotes de conteúdo serão adicionados em etapas.").size(11.0).color(MUTED));
            }
        }
    }

    fn timeline(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Linha do tempo").strong().color(TEXT));
            ui.separator();
            let _ = Self::button(ui, "↶");
            let _ = Self::button(ui, "↷");
            let _ = Self::button(ui, "✂ Dividir");
            let _ = Self::button(ui, "⌫ Excluir");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("＋").clicked() { self.zoom = (self.zoom + 0.15).min(2.5); }
                ui.label(RichText::new(format!("{:.0}%", self.zoom * 100.0)).size(10.0).color(MUTED));
                if ui.small_button("－").clicked() { self.zoom = (self.zoom - 0.15).max(0.5); }
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.set_min_height(116.0);
            ui.vertical(|ui| {
                ui.add_space(17.0);
                for track in ["Vídeo 1", "Áudio 1"] {
                    ui.add_sized([67.0, 34.0], egui::Label::new(RichText::new(track).size(10.0).color(MUTED)));
                }
            });
            ui.vertical(|ui| {
                let width = (ui.available_width() - 8.0).max(300.0);
                let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 105.0), egui::Sense::click_and_drag());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 4.0, Color32::from_rgb(20, 22, 24));
                for i in 0..=12 {
                    let x = rect.left() + (i as f32 / 12.0) * rect.width();
                    painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], Stroke::new(1.0, Color32::from_rgb(39, 42, 46)));
                    if i < 12 {
                        painter.text(egui::pos2(x + 3.0, rect.top() + 3.0), egui::Align2::LEFT_TOP,
                            format!("{}s", i), FontId::proportional(9.0), MUTED);
                    }
                }
                let mut x = rect.left() + 3.0;
                let scale = 34.0 * self.zoom;
                for (i, clip) in self.clips.iter().enumerate() {
                    let y = if clip.color == AUDIO { rect.top() + 65.0 } else { rect.top() + 23.0 };
                    let w = (clip.duration * scale).max(42.0);
                    let clip_rect = egui::Rect::from_min_size(egui::pos2(x, y), Vec2::new(w - 3.0, 30.0));
                    painter.rect_filled(clip_rect, 4.0, clip.color);
                    if i == self.selected_clip {
                        painter.rect_stroke(clip_rect, 4.0, Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Inside);
                    }
                    painter.text(clip_rect.left_center() + Vec2::new(6.0, 0.0), egui::Align2::LEFT_CENTER,
                        clip.name.as_str(), FontId::proportional(9.0), Color32::WHITE);
                    if response.clicked() && response.interact_pointer_pos().is_some_and(|p| clip_rect.contains(p)) {
                        self.selected_clip = i;
                    }
                    x += w;
                }
                let px = rect.left() + self.playhead * scale;
                painter.line_segment([egui::pos2(px, rect.top()), egui::pos2(px, rect.bottom())], Stroke::new(2.0, Color32::from_rgb(255, 83, 83)));
                painter.circle_filled(egui::pos2(px, rect.top() + 2.0), 4.0, Color32::from_rgb(255, 83, 83));
                if response.dragged() || response.clicked() {
                    if let Some(pointer) = response.interact_pointer_pos() {
                        self.playhead = ((pointer.x - rect.left()) / scale).max(0.0);
                    }
                }
            });
        });
    }
}

impl eframe::App for MagoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.workspace {
            egui::TopBottomPanel::top("editor_top").exact_height(48.0).frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(12, 5))).show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if Self::button(ui, "‹ Início").clicked() { self.workspace = false; }
                    ui.separator();
                    ui.label(RichText::new("M").size(21.0).strong().color(ACCENT));
                    ui.label(RichText::new("MAGO").strong().color(TEXT));
                    ui.separator();
                    ui.label(RichText::new(self.project.as_ref().map(|p| p.name.as_str()).unwrap_or("Projeto sem nome")).color(TEXT));
                    ui.label(RichText::new("•").color(MUTED));
                    ui.label(RichText::new(self.project.as_ref().map(|p| p.resolution.as_str()).unwrap_or("1920 × 1080")).size(10.0).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if Self::accent_button(ui, "Exportar").clicked() { self.notice = Some("O painel de exportação será conectado ao renderizador nas próximas etapas.".into()); }
                        let _ = Self::button(ui, "Compartilhar");
                        let _ = Self::button(ui, "Salvar");
                    });
                });
            });
            egui::TopBottomPanel::bottom("timeline_panel").resizable(true).default_height(205.0).min_height(145.0).frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(10))).show(ctx, |ui| self.timeline(ui));
            egui::SidePanel::left("tools").exact_width(76.0).resizable(false).frame(egui::Frame::new().fill(Color32::from_rgb(23, 25, 28)).inner_margin(egui::Margin::same(6))).show(ctx, |ui| {
                for (i, (symbol, name)) in [("▧", "Mídia"), ("♫", "Áudio"), ("T", "Texto"), ("✧", "Stickers"), ("◇", "Efeitos"), ("⇄", "Transições"), ("◐", "Filtros")].iter().enumerate() {
                    let active = self.active_tool == i;
                    let color = if active { ACCENT } else { MUTED };
                    if ui.add_sized([62.0, 54.0], egui::Button::new(egui::RichText::new(format!("{}\n{}", symbol, name)).size(10.0).color(color)).fill(if active { Color32::from_rgb(31, 55, 43) } else { Color32::TRANSPARENT }).stroke(Stroke::NONE).corner_radius(6.0)).clicked() {
                        self.active_tool = i;
                        self.active_media_tab = i;
                    }
                }
            });
            egui::SidePanel::left("media_panel").exact_width(270.0).resizable(true).frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(10))).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Biblioteca").strong().color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { let _ = ui.small_button("•••"); });
                });
                self.media_library(ui);
            });
            egui::SidePanel::right("inspector").exact_width(245.0).resizable(true).frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(12))).show(ctx, |ui| {
                ui.label(RichText::new("Detalhes").strong().size(14.0).color(TEXT));
                ui.separator();
                if let Some(clip) = self.clips.get(self.selected_clip) {
                    ui.label(RichText::new(&clip.name).strong().color(ACCENT));
                    ui.add_space(8.0);
                    Self::label(ui, "TRANSFORMAÇÃO");
                    ui.label("Posição");
                    ui.horizontal(|ui| { let mut x = 0.0; let mut y = 0.0; ui.add(egui::DragValue::new(&mut x).prefix("X ")); ui.add(egui::DragValue::new(&mut y).prefix("Y ")); });
                    ui.label("Escala");
                    let mut scale = 100.0;
                    ui.add(egui::Slider::new(&mut scale, 0.0..=300.0).suffix("%"));
                    ui.label("Rotação");
                    let mut rotation = 0.0;
                    ui.add(egui::Slider::new(&mut rotation, -180.0..=180.0).suffix("°"));
                    ui.add_space(14.0);
                    Self::label(ui, "ÁUDIO");
                    let mut volume = 100.0;
                    ui.add(egui::Slider::new(&mut volume, 0.0..=200.0).suffix("%"));
                    ui.add_space(12.0);
                    Self::label(ui, "VELOCIDADE");
                    let mut speed = 1.0;
                    ui.add(egui::Slider::new(&mut speed, 0.25..=4.0).suffix("x"));
                } else {
                    ui.label(RichText::new("Selecione um clipe na timeline para editar suas propriedades.").color(MUTED));
                }
            });
            egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(14))).show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Pré-visualização").strong().color(TEXT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let _ = Self::button(ui, "Ajustar");
                            ui.label(RichText::new("16:9").size(10.0).color(MUTED));
                        });
                    });
                    ui.add_space(8.0);
                    let available = ui.available_size();
                    let h = (available.y - 65.0).min(available.x * 0.5625).max(150.0);
                    let w = h * 16.0 / 9.0;
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(w.min(available.x), h), egui::Sense::hover());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 3.0, Color32::from_rgb(7, 8, 10));
                    painter.rect_stroke(rect, 3.0, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
                    painter.circle_filled(rect.center(), 25.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22));
                    painter.text(rect.center(), egui::Align2::CENTER_CENTER, "▶", FontId::proportional(24.0), TEXT);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{:02}:{:02}", (self.playhead / 60.0) as u32, self.playhead as u32 % 60)).monospace().color(TEXT));
                        if Self::button(ui, "⏮").clicked() { self.playhead = 0.0; }
                        if Self::accent_button(ui, if self.playing { "Ⅱ" } else { "▶" }).clicked() { self.playing = !self.playing; }
                        if Self::button(ui, "⏭").clicked() { self.playhead += 1.0; }
                        ui.label(RichText::new("00:17").monospace().size(11.0).color(MUTED));
                    });
                });
            });
        } else {
            egui::TopBottomPanel::top("home_top").exact_height(56.0).frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(18, 0))).show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("M").size(25.0).strong().color(ACCENT));
                    ui.label(RichText::new("MAGO EDITOR").size(16.0).strong().color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if Self::accent_button(ui, "＋ Novo projeto").clicked() { self.show_new_project = true; }
                        ui.label(RichText::new("EDITOR DE VÍDEO").size(10.0).color(MUTED));
                    });
                });
            });
            egui::SidePanel::left("home_sidebar").exact_width(190.0).resizable(false).frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(14))).show(ctx, |ui| {
                Self::label(ui, "WORKSPACE");
                ui.add_space(10.0);
                let _ = ui.selectable_label(true, "⌂   Início");
                let _ = ui.selectable_label(false, "▤   Projetos");
                let _ = ui.selectable_label(false, "✧   Modelos");
                ui.add_space(20.0);
                Self::label(ui, "BIBLIOTECA");
                let _ = ui.selectable_label(false, "▧   Mídia");
                let _ = ui.selectable_label(false, "♫   Áudio");
            });
            egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(28))).show(ctx, |ui| {
                ui.label(RichText::new("Edite como quiser.").size(28.0).strong().color(TEXT));
                ui.label(RichText::new("Uma experiência de edição completa, com um fluxo simples e direto.").color(MUTED));
                ui.add_space(24.0);
                egui::Frame::new().fill(Color32::from_rgb(25, 43, 34)).stroke(Stroke::new(1.0, Color32::from_rgb(45, 89, 62))).corner_radius(12.0).inner_margin(egui::Margin::same(24)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("MAGO STUDIO").size(10.0).strong().color(ACCENT));
                            ui.add_space(8.0);
                            ui.label(RichText::new("Sua próxima edição\ncomeça agora.").size(25.0).strong().color(TEXT));
                            ui.add_space(10.0);
                            if Self::accent_button(ui, "Criar novo projeto  →").clicked() { self.show_new_project = true; }
                        });
                    });
                });
                ui.add_space(24.0);
                ui.label(RichText::new("Projetos recentes").size(18.0).strong().color(TEXT));
                ui.add_space(10.0);
                if let Some(project) = &self.project {
                    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(8.0).inner_margin(14.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("▶").size(22.0).color(ACCENT));
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&project.name).strong().color(TEXT));
                                ui.label(RichText::new(&project.resolution).size(10.0).color(MUTED));
                            });
                            if Self::button(ui, "Abrir").clicked() { self.workspace = true; }
                        });
                    });
                } else {
                    ui.label(RichText::new("Nenhum projeto ainda. Crie um para abrir o editor.").color(MUTED));
                }
            });
        }
        if let Some(message) = &self.notice {
            egui::TopBottomPanel::bottom("notice").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(message).size(11.0).color(ACCENT));
                    if ui.small_button("×").clicked() { self.notice = None; }
                });
            });
        }
        self.show_project_dialog(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Mago Editor")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1100.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native("Mago Editor", options, Box::new(|cc| Ok(Box::new(MagoApp::new(cc)))))
}
