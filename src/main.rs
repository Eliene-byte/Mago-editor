use eframe::egui;
use egui::{Color32, FontId, RichText, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::{path::{Path, PathBuf}, process::Command, sync::mpsc::{self, Receiver}, thread, time::Instant};

const BG: Color32 = Color32::from_rgb(16, 17, 19);
const PANEL: Color32 = Color32::from_rgb(29, 31, 34);
const PANEL_2: Color32 = Color32::from_rgb(36, 39, 43);
const BORDER: Color32 = Color32::from_rgb(55, 59, 64);
const TEXT: Color32 = Color32::from_rgb(239, 241, 243);
const MUTED: Color32 = Color32::from_rgb(151, 157, 165);
const ACCENT: Color32 = Color32::from_rgb(45, 205, 125);
const VIDEO: Color32 = Color32::from_rgb(50, 126, 91);
const AUDIO: Color32 = Color32::from_rgb(91, 106, 177);

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum MediaKind { Video, Audio, Image, Other }

impl MediaKind {
    fn from_path(path: &Path) -> Self {
        match path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
            "mp4" | "mov" | "mkv" | "avi" | "webm" | "m4v" | "wmv" => Self::Video,
            "mp3" | "wav" | "aac" | "m4a" | "ogg" | "flac" => Self::Audio,
            "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" => Self::Image,
            _ => Self::Other,
        }
    }
    fn label(self) -> &'static str {
        match self { Self::Video => "Vídeo", Self::Audio => "Áudio", Self::Image => "Imagem", Self::Other => "Arquivo" }
    }
    fn color(self) -> Color32 {
        match self { Self::Video => VIDEO, Self::Audio => AUDIO, Self::Image => Color32::from_rgb(155, 119, 69), Self::Other => MUTED }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct MediaItem {
    path: PathBuf,
    kind: MediaKind,
    duration: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TimelineClip {
    media_index: usize,
    start: f32,
    source_in: f32,
    duration: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ProjectFile {
    format_version: u32,
    name: String,
    width: u32,
    height: u32,
    media: Vec<MediaItem>,
    clips: Vec<TimelineClip>,
}

struct MagoApp {
    project: ProjectFile,
    project_path: Option<PathBuf>,
    project_name: String,
    resolution: usize,
    show_new_project: bool,
    workspace: bool,
    active_tool: usize,
    selected_clip: Option<usize>,
    playhead: f32,
    zoom: f32,
    playing: bool,
    last_frame: Instant,
    frame_rx: Receiver<(PathBuf, u32, Result<egui::ColorImage, String>)>,
    frame_sender: Option<mpsc::Sender<(PathBuf, u32, Result<egui::ColorImage, String>)>>,
    frame_pending: bool,
    requested_frame: Option<(PathBuf, u32)>,
    preview_texture: Option<egui::TextureHandle>,
    preview_error: Option<String>,
    notice: Option<String>,
}

impl Default for MagoApp {
    fn default() -> Self {
        Self {
            project: ProjectFile {
                format_version: 1, name: "Meu projeto".into(), width: 1920, height: 1080,
                media: Vec::new(), clips: Vec::new(),
            },
            project_path: None,
            project_name: "Meu projeto".into(),
            resolution: 1,
            show_new_project: false,
            workspace: false,
            active_tool: 0,
            selected_clip: None,
            playhead: 0.0,
            zoom: 1.0,
            playing: false,
            last_frame: Instant::now(),
            frame_rx: mpsc::channel().1,
            frame_sender: None,
            frame_pending: false,
            requested_frame: None,
            preview_texture: None,
            preview_error: None,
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
        style.visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT);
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
        let mut app = Self::default();
        let (tx, rx) = mpsc::channel();
        app.frame_rx = rx;
        app.frame_sender = Some(tx);
        app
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

    fn probe_duration(path: &Path) -> f32 {
        let output = Command::new("ffprobe")
            .args(["-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1"])
            .arg(path).output();
        if let Ok(output) = output {
            if output.status.success() {
                if let Ok(value) = String::from_utf8_lossy(&output.stdout).trim().parse::<f32>() {
                    if value.is_finite() && value > 0.0 { return value; }
                }
            }
        }
        5.0
    }

    fn request_preview_frame(&mut self) {
        if self.frame_pending { return; }
        let Some(clip) = self.project.clips.iter().find(|c| self.playhead >= c.start && self.playhead <= c.start + c.duration) else {
            self.preview_texture = None;
            self.requested_frame = None;
            return;
        };
        let Some(media) = self.project.media.get(clip.media_index) else { return; };
        if media.kind != MediaKind::Video && media.kind != MediaKind::Image { return; }
        let path = media.path.clone();
        let source_time = if media.kind == MediaKind::Image { 0.0 } else { (clip.source_in + (self.playhead - clip.start)).max(0.0) };
        let bucket = (source_time * 5.0).floor() as u32;
        let key = (path.clone(), bucket);
        if self.requested_frame.as_ref() == Some(&key) { return; }
        let Some(sender) = self.frame_sender.clone() else { return; };
        self.frame_pending = true;
        self.requested_frame = Some(key.clone());
        thread::spawn(move || {
            let result = (|| -> Result<egui::ColorImage, String> {
                let output = Command::new("ffmpeg")
                    .args(["-hide_banner", "-loglevel", "error", "-ss"])
                    .arg(format!("{source_time:.3}"))
                    .arg("-i").arg(&path)
                    .args(["-frames:v", "1", "-vf", "scale=1280:720:force_original_aspect_ratio=decrease", "-f", "image2pipe", "-vcodec", "png", "pipe:1"])
                    .output().map_err(|e| format!("Não foi possível iniciar o FFmpeg: {e}. Instale FFmpeg e adicione-o ao PATH."))?;
                if !output.status.success() || output.stdout.is_empty() {
                    return Err("O FFmpeg não conseguiu decodificar este quadro.".into());
                }
                let image = image::load_from_memory(&output.stdout)
                    .map_err(|e| format!("Falha ao ler quadro decodificado: {e}"))?
                    .to_rgba8();
                let size = [image.width() as usize, image.height() as usize];
                Ok(egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
            })();
            let _ = sender.send((path, bucket, result));
        });
    }

    fn update_preview_engine(&mut self, ctx: &egui::Context) {
        while let Ok((path, bucket, result)) = self.frame_rx.try_recv() {
            self.frame_pending = false;
            match result {
                Ok(image) => {
                    self.preview_texture = Some(ctx.load_texture("mago-preview", image, egui::TextureOptions::LINEAR));
                    self.preview_error = None;
                }
                Err(error) => self.preview_error = Some(error),
            }
            // The next update can request a newer frame if playback advanced.
            let _ = (path, bucket);
        }
        self.request_preview_frame();
        if self.frame_pending { ctx.request_repaint_after(std::time::Duration::from_millis(100)); }
    }

    fn import_media(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("Mídia", &["mp4","mov","mkv","avi","webm","m4v","mp3","wav","aac","m4a","ogg","flac","png","jpg","jpeg","webp","bmp","gif"])
            .add_filter("Todos os arquivos", &["*"])
            .pick_files();
        if let Some(files) = picked {
            let mut added = 0usize;
            for path in files {
                if self.project.media.iter().any(|m| m.path == path) { continue; }
                let kind = MediaKind::from_path(&path);
                let duration = if kind == MediaKind::Audio || kind == MediaKind::Video { Self::probe_duration(&path) } else { 5.0 };
                self.project.media.push(MediaItem { path, kind, duration });
                added += 1;
            }
            self.notice = Some(if added == 0 { "Nenhum arquivo novo foi importado.".into() }
                else { format!("{added} arquivo(s) importado(s) para a biblioteca.") });
        }
    }

    fn add_to_timeline(&mut self, media_index: usize) {
        if let Some(media) = self.project.media.get(media_index) {
            let start = self.project.clips.iter().map(|c| c.start + c.duration).fold(0.0_f32, f32::max);
            self.project.clips.push(TimelineClip {
                media_index, start, source_in: 0.0, duration: media.duration.max(0.5),
            });
            self.selected_clip = Some(self.project.clips.len() - 1);
            self.notice = Some("Clipe adicionado à timeline.".into());
        }
    }

    fn save_project(&mut self) {
        let path = if let Some(path) = &self.project_path {
            Some(path.clone())
        } else {
            rfd::FileDialog::new().set_file_name(format!("{}.mago", self.project.name))
                .add_filter("Projeto Mago", &["mago"]).save_file()
        };
        if let Some(path) = path {
            match serde_json::to_vec_pretty(&self.project)
                .map_err(|e| e.to_string())
                .and_then(|bytes| std::fs::write(&path, bytes).map_err(|e| e.to_string())) {
                Ok(()) => {
                    self.project_path = Some(path);
                    self.notice = Some("Projeto salvo com sucesso.".into());
                }
                Err(error) => self.notice = Some(format!("Falha ao salvar projeto: {error}")),
            }
        }
    }

    fn open_project(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter("Projeto Mago", &["mago"]).pick_file() {
            match std::fs::read(&path).map_err(|e| e.to_string())
                .and_then(|bytes| serde_json::from_slice::<ProjectFile>(&bytes).map_err(|e| e.to_string())) {
                Ok(project) if project.format_version == 1 => {
                    self.project = project;
                    self.preview_texture = None;
                    self.requested_frame = None;
                    self.preview_error = None;
                    self.project_path = Some(path);
                    self.selected_clip = None;
                    self.playhead = 0.0;
                    self.workspace = true;
                    self.notice = Some("Projeto aberto.".into());
                }
                Ok(_) => self.notice = Some("Versão de projeto não reconhecida.".into()),
                Err(error) => self.notice = Some(format!("Não foi possível abrir: {error}")),
            }
        }
    }

    fn create_project(&mut self) {
        let (width, height) = [(1280,720), (1920,1080), (2560,1440), (3840,2160)][self.resolution];
        if self.project_name.trim().is_empty() {
            self.notice = Some("Digite um nome para o projeto.".into());
            return;
        }
        self.preview_texture = None;
        self.requested_frame = None;
        self.preview_error = None;
        self.project = ProjectFile {
            format_version: 1, name: self.project_name.trim().into(), width, height,
            media: Vec::new(), clips: Vec::new(),
        };
        self.project_path = None;
        self.workspace = true;
        self.show_new_project = false;
        self.playhead = 0.0;
        self.selected_clip = None;
    }

    fn split_selected(&mut self) {
        let Some(index) = self.selected_clip else { return; };
        let Some(clip) = self.project.clips.get(index).cloned() else { return; };
        let local = self.playhead - clip.start;
        if local < 0.15 || local > clip.duration - 0.15 {
            self.notice = Some("Posicione o cursor dentro do clipe para dividi-lo.".into());
            return;
        }
        let right = TimelineClip {
            media_index: clip.media_index,
            start: clip.start + local,
            source_in: clip.source_in + local,
            duration: clip.duration - local,
        };
        self.project.clips[index].duration = local;
        self.project.clips.insert(index + 1, right);
        self.selected_clip = Some(index + 1);
        self.notice = Some("Clipe dividido.".into());
    }

    fn delete_selected(&mut self) {
        if let Some(index) = self.selected_clip {
            if index < self.project.clips.len() {
                self.project.clips.remove(index);
                self.selected_clip = if self.project.clips.is_empty() { None }
                    else { Some(index.min(self.project.clips.len() - 1)) };
            }
        }
    }

    fn duration(&self) -> f32 {
        self.project.clips.iter().map(|c| c.start + c.duration).fold(0.0_f32, f32::max).max(10.0)
    }

    fn show_project_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_new_project { return; }
        egui::Window::new("Novo projeto").collapsible(false).resizable(false)
            .default_width(350.0).show(ctx, |ui| {
                ui.label("Nome do projeto");
                ui.add(egui::TextEdit::singleline(&mut self.project_name).desired_width(f32::INFINITY));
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
            ui.label(RichText::new("Arquivos do projeto").strong().color(TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if Self::accent_button(ui, "＋ Importar").clicked() { self.import_media(); }
            });
        });
        ui.separator();
        if self.project.media.is_empty() {
            ui.add_space(20.0);
            ui.label(RichText::new("Sua biblioteca está vazia.").color(MUTED));
            ui.label(RichText::new("Importe vídeos, imagens ou áudios para começar.").size(11.0).color(MUTED));
        } else {
            let mut add_index = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (index, media) in self.project.media.iter().enumerate() {
                    egui::Frame::new().fill(PANEL_2).corner_radius(6.0).inner_margin(6.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(Vec2::new(43.0, 34.0), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 4.0, media.kind.color());
                            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER,
                                if media.kind == MediaKind::Audio { "♫" } else if media.kind == MediaKind::Image { "▧" } else { "▶" },
                                FontId::proportional(15.0), TEXT);
                            ui.vertical(|ui| {
                                let name = media.path.file_name().and_then(|n| n.to_str()).unwrap_or("Arquivo");
                                ui.label(RichText::new(name).size(10.5).color(TEXT));
                                ui.label(RichText::new(format!("{} • {:.1}s", media.kind.label(), media.duration)).size(9.0).color(MUTED));
                            });
                            if ui.small_button("＋").on_hover_text("Adicionar à timeline").clicked() { add_index = Some(index); }
                        });
                    });
                }
            });
            if let Some(index) = add_index { self.add_to_timeline(index); }
        }
    }

    fn timeline(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Linha do tempo").strong().color(TEXT));
            if Self::button(ui, "✂ Dividir").clicked() { self.split_selected(); }
            if Self::button(ui, "⌫ Excluir").clicked() { self.delete_selected(); }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("＋").clicked() { self.zoom = (self.zoom + 0.15).min(3.0); }
                ui.label(RichText::new(format!("{:.0}%", self.zoom * 100.0)).size(10.0).color(MUTED));
                if ui.small_button("－").clicked() { self.zoom = (self.zoom - 0.15).max(0.4); }
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.set_min_height(105.0);
            ui.vertical(|ui| {
                ui.add_space(18.0);
                ui.add_sized([65.0, 35.0], egui::Label::new(RichText::new("Vídeo 1").size(10.0).color(MUTED)));
                ui.add_sized([65.0, 35.0], egui::Label::new(RichText::new("Áudio 1").size(10.0).color(MUTED)));
            });
            ui.vertical(|ui| {
                let width = (ui.available_width() - 4.0).max(250.0);
                let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 94.0), egui::Sense::click_and_drag());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 4.0, Color32::from_rgb(20, 22, 24));
                let seconds = (width / (45.0 * self.zoom)).max(8.0).min(120.0);
                for i in 0..=(seconds as usize) {
                    let x = rect.left() + (i as f32 / seconds) * rect.width();
                    painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], Stroke::new(1.0, Color32::from_rgb(39, 42, 46)));
                    if i % 2 == 0 {
                        painter.text(egui::pos2(x + 3.0, rect.top() + 2.0), egui::Align2::LEFT_TOP,
                            format!("{i}s"), FontId::proportional(9.0), MUTED);
                    }
                }
                let scale = rect.width() / seconds;
                let mut clicked_clip = None;
                for (i, clip) in self.project.clips.iter().enumerate() {
                    let kind = self.project.media.get(clip.media_index).map(|m| m.kind).unwrap_or(MediaKind::Other);
                    let y = if kind == MediaKind::Audio { rect.top() + 59.0 } else { rect.top() + 23.0 };
                    let clip_rect = egui::Rect::from_min_size(
                        egui::pos2(rect.left() + clip.start * scale, y),
                        Vec2::new((clip.duration * scale - 2.0).max(8.0), 28.0));
                    painter.rect_filled(clip_rect, 4.0, kind.color());
                    if self.selected_clip == Some(i) {
                        painter.rect_stroke(clip_rect, 4.0, Stroke::new(2.0_f32, Color32::WHITE), egui::StrokeKind::Inside);
                    }
                    let name = self.project.media.get(clip.media_index)
                        .and_then(|m| m.path.file_name()).and_then(|n| n.to_str()).unwrap_or("Mídia");
                    painter.text(clip_rect.left_center() + Vec2::new(5.0, 0.0), egui::Align2::LEFT_CENTER,
                        name, FontId::proportional(9.0), Color32::WHITE);
                    if response.clicked() && response.interact_pointer_pos().is_some_and(|p| clip_rect.contains(p)) {
                        clicked_clip = Some(i);
                    }
                }
                if let Some(index) = clicked_clip { self.selected_clip = Some(index); }
                if response.dragged() || (response.clicked() && clicked_clip.is_none()) {
                    if let Some(pointer) = response.interact_pointer_pos() {
                        self.playhead = ((pointer.x - rect.left()) / scale).clamp(0.0, seconds);
                    }
                }
                let px = rect.left() + self.playhead * scale;
                painter.line_segment([egui::pos2(px, rect.top()), egui::pos2(px, rect.bottom())], Stroke::new(2.0, Color32::from_rgb(255, 83, 83)));
                painter.circle_filled(egui::pos2(px, rect.top() + 2.0), 4.0, Color32::from_rgb(255, 83, 83));
            });
        });
    }
}

impl eframe::App for MagoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.playing {
            let now = Instant::now();
            self.playhead += now.duration_since(self.last_frame).as_secs_f32();
            if self.playhead >= self.duration() { self.playhead = 0.0; }
            self.last_frame = now;
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else {
            self.last_frame = Instant::now();
        }

        if self.workspace {
            self.update_preview_engine(ctx);
            egui::TopBottomPanel::top("editor_top").exact_height(48.0)
                .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(12, 5))).show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if Self::button(ui, "‹ Início").clicked() { self.workspace = false; self.playing = false; }
                    ui.separator();
                    ui.label(RichText::new("M").size(21.0).strong().color(ACCENT));
                    ui.label(RichText::new("MAGO").strong().color(TEXT));
                    ui.separator();
                    ui.label(RichText::new(&self.project.name).color(TEXT));
                    ui.label(RichText::new(format!("{} × {}", self.project.width, self.project.height)).size(10.0).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if Self::accent_button(ui, "Exportar").clicked() {
                            self.notice = Some("Exportação será habilitada quando o renderizador FFmpeg for integrado.".into());
                        }
                        if Self::button(ui, "Salvar").clicked() { self.save_project(); }
                        if Self::button(ui, "Abrir").clicked() { self.open_project(); }
                    });
                });
            });
            egui::TopBottomPanel::bottom("timeline_panel").resizable(true).default_height(205.0).min_height(145.0)
                .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(10)))
                .show(ctx, |ui| self.timeline(ui));
            egui::SidePanel::left("tools").exact_width(76.0).resizable(false)
                .frame(egui::Frame::new().fill(Color32::from_rgb(23, 25, 28)).inner_margin(egui::Margin::same(6)))
                .show(ctx, |ui| {
                for (i, (symbol, name)) in [("▧","Mídia"),("♫","Áudio"),("T","Texto"),("✧","Stickers"),("◇","Efeitos"),("⇄","Transições"),("◐","Filtros")].iter().enumerate() {
                    let active = self.active_tool == i;
                    let color = if active { ACCENT } else { MUTED };
                    if ui.add_sized([62.0, 54.0], egui::Button::new(RichText::new(format!("{symbol}\n{name}")).size(10.0).color(color))
                        .fill(if active { Color32::from_rgb(31,55,43) } else { Color32::TRANSPARENT }).stroke(Stroke::NONE).corner_radius(6.0)).clicked() {
                        self.active_tool = i;
                    }
                }
            });
            egui::SidePanel::left("media_panel").exact_width(275.0).resizable(true)
                .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(10)))
                .show(ctx, |ui| self.media_library(ui));
            egui::SidePanel::right("inspector").exact_width(235.0).resizable(true)
                .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::same(12))).show(ctx, |ui| {
                ui.label(RichText::new("Detalhes").strong().size(14.0).color(TEXT));
                ui.separator();
                if let Some(index) = self.selected_clip {
                    if let Some(clip) = self.project.clips.get(index) {
                        let name = self.project.media.get(clip.media_index).and_then(|m| m.path.file_name()).and_then(|n| n.to_str()).unwrap_or("Clipe");
                        ui.label(RichText::new(name).strong().color(ACCENT));
                        ui.add_space(8.0);
                        Self::label(ui, "CLIPE");
                        ui.label(format!("Início: {:.2}s", clip.start));
                        ui.label(format!("Duração: {:.2}s", clip.duration));
                        ui.label(format!("Origem: {:.2}s", clip.source_in));
                    }
                } else {
                    ui.label(RichText::new("Selecione um clipe na timeline.").color(MUTED));
                }
                ui.add_space(14.0);
                Self::label(ui, "PROJETO");
                ui.label(format!("{} × {}", self.project.width, self.project.height));
                ui.label(format!("{} arquivo(s) na biblioteca", self.project.media.len()));
            });
            egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(14))).show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Pré-visualização").strong().color(TEXT));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("{}:{}", (self.playhead/60.0) as u32, (self.playhead as u32)%60)).monospace().color(MUTED));
                        });
                    });
                    ui.add_space(8.0);
                    let available = ui.available_size();
                    let h = (available.y - 65.0).min(available.x * 0.5625).max(120.0);
                    let w = (h * self.project.width as f32 / self.project.height.max(1) as f32).min(available.x);
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 3.0, Color32::from_rgb(7,8,10));
                    painter.rect_stroke(rect, 3.0, Stroke::new(1.0, BORDER), egui::StrokeKind::Inside);
                    let current = self.project.clips.iter().find(|c| self.playhead >= c.start && self.playhead <= c.start + c.duration);
                    if let Some(clip) = current {
                        if let Some(media) = self.project.media.get(clip.media_index) {
                            if let Some(texture) = &self.preview_texture {
                                let image_size = texture.size_vec2();
                                let fit = (rect.width() / image_size.x).min(rect.height() / image_size.y);
                                let size = image_size * fit;
                                let image_rect = egui::Rect::from_center_size(rect.center(), size);
                                painter.image(texture.id(), image_rect,
                                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                            } else {
                                let filename = media.path.file_name().and_then(|n| n.to_str()).unwrap_or("Mídia");
                                let message = self.preview_error.as_deref().unwrap_or("Preparando prévia com FFmpeg…");
                                painter.text(rect.center(), egui::Align2::CENTER_CENTER,
                                    format!("{filename}\n\n{message}"), FontId::proportional(14.0), TEXT);
                            }
                        }
                    } else {
                        painter.text(rect.center(), egui::Align2::CENTER_CENTER,
                            "Adicione um clipe à timeline", FontId::proportional(15.0), MUTED);
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if Self::button(ui, "⏮").clicked() { self.playhead = 0.0; }
                        if Self::accent_button(ui, if self.playing { "Ⅱ Pausar" } else { "▶ Reproduzir" }).clicked() {
                            self.playing = !self.playing;
                            self.last_frame = Instant::now();
                        }
                        if Self::button(ui, "⏭").clicked() { self.playhead = (self.playhead + 1.0).min(self.duration()); }
                    });
                });
            });
        } else {
            egui::TopBottomPanel::top("home_top").exact_height(56.0)
                .frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(18,0))).show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("M").size(25.0).strong().color(ACCENT));
                    ui.label(RichText::new("MAGO EDITOR").size(16.0).strong().color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if Self::accent_button(ui, "＋ Novo projeto").clicked() { self.show_new_project = true; }
                        if Self::button(ui, "Abrir projeto").clicked() { self.open_project(); }
                    });
                });
            });
            egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::same(28))).show(ctx, |ui| {
                ui.label(RichText::new("Seu estúdio de edição.").size(28.0).strong().color(TEXT));
                ui.label(RichText::new("Importe seus arquivos, organize a timeline e salve seu projeto.").color(MUTED));
                ui.add_space(24.0);
                egui::Frame::new().fill(Color32::from_rgb(25,43,34)).stroke(Stroke::new(1.0, Color32::from_rgb(45,89,62)))
                    .corner_radius(12.0).inner_margin(egui::Margin::same(24)).show(ui, |ui| {
                    ui.label(RichText::new("MAGO STUDIO").size(10.0).strong().color(ACCENT));
                    ui.add_space(8.0);
                    ui.label(RichText::new("Sua próxima edição\ncomeça agora.").size(25.0).strong().color(TEXT));
                    ui.add_space(10.0);
                    if Self::accent_button(ui, "Criar novo projeto  →").clicked() { self.show_new_project = true; }
                });
                ui.add_space(22.0);
                ui.label(RichText::new("Projeto atual").size(18.0).strong().color(TEXT));
                if self.project_path.is_some() || !self.project.media.is_empty() || !self.project.clips.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&self.project.name).strong().color(TEXT));
                        if Self::button(ui, "Continuar editando").clicked() { self.workspace = true; }
                        if Self::button(ui, "Salvar").clicked() { self.save_project(); }
                    });
                } else {
                    ui.label(RichText::new("Nenhum projeto aberto.").color(MUTED));
                }
            });
        }

        if let Some(message) = self.notice.clone() {
            let mut dismiss_notice = false;
            egui::TopBottomPanel::bottom("notice").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&message).size(11.0).color(ACCENT));
                    if ui.small_button("×").clicked() { dismiss_notice = true; }
                });
            });
            if dismiss_notice { self.notice = None; }
        }
        self.show_project_dialog(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Mago Editor")
            .with_inner_size([1440.0, 900.0]).with_min_inner_size([1100.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native("Mago Editor", options, Box::new(|cc| Ok(Box::new(MagoApp::new(cc)))))
}
