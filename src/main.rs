use eframe::egui;
use egui::{Color32, FontId, RichText, Stroke, Vec2};

const BG: Color32 = Color32::from_rgb(17, 19, 20);
const PANEL: Color32 = Color32::from_rgb(24, 27, 28);
const PANEL_HOVER: Color32 = Color32::from_rgb(34, 39, 38);
const BORDER: Color32 = Color32::from_rgb(48, 54, 52);
const TEXT: Color32 = Color32::from_rgb(237, 241, 238);
const MUTED: Color32 = Color32::from_rgb(145, 155, 149);
const GREEN: Color32 = Color32::from_rgb(48, 210, 125);
const GREEN_DARK: Color32 = Color32::from_rgb(24, 105, 66);

#[derive(Clone)]
struct Project {
    name: String,
    resolution: String,
    updated: String,
}

#[derive(PartialEq, Clone, Copy)]
enum Page { Home, Projects, Templates }

struct MagoApp {
    page: Page,
    projects: Vec<Project>,
    show_new_project: bool,
    project_name: String,
    project_resolution: usize,
    notice: Option<String>,
}

impl Default for MagoApp {
    fn default() -> Self {
        Self {
            page: Page::Home,
            projects: Vec::new(),
            show_new_project: false,
            project_name: "Meu projeto".to_owned(),
            project_resolution: 1,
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
        style.visuals.extreme_bg_color = Color32::from_rgb(12, 14, 14);
        style.visuals.faint_bg_color = PANEL;
        style.visuals.selection.bg_fill = GREEN_DARK;
        style.visuals.selection.stroke = Stroke::new(1.0, GREEN);
        style.visuals.widgets.noninteractive.bg_fill = PANEL;
        style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        style.visuals.widgets.inactive.bg_fill = PANEL;
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, MUTED);
        style.visuals.widgets.hovered.bg_fill = PANEL_HOVER;
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
        style.visuals.widgets.active.bg_fill = GREEN_DARK;
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, TEXT);
        style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        style.spacing.button_padding = Vec2::new(13.0, 9.0);
        cc.egui_ctx.set_style(style);
        Self::default()
    }

    fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
        ui.add(egui::Button::new(RichText::new(label).color(Color32::from_rgb(9, 23, 15)).strong())
            .fill(GREEN).stroke(Stroke::NONE).corner_radius(8.0))
    }

    fn quiet_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
        ui.add(egui::Button::new(RichText::new(label).color(TEXT))
            .fill(PANEL).stroke(Stroke::new(1.0, BORDER)).corner_radius(8.0))
    }

    fn sidebar_item(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
        let fill = if active { Color32::from_rgb(31, 61, 45) } else { PANEL };
        let color = if active { GREEN } else { MUTED };
        ui.add_sized([ui.available_width(), 38.0],
            egui::Button::new(RichText::new(label).color(color).size(14.0))
                .fill(fill).stroke(Stroke::NONE).corner_radius(7.0))
    }

    fn section_title(ui: &mut egui::Ui, title: &str, subtitle: &str) {
        ui.label(RichText::new(title).size(22.0).strong().color(TEXT));
        ui.add_space(3.0);
        ui.label(RichText::new(subtitle).size(13.0).color(MUTED));
    }

    fn project_card(ui: &mut egui::Ui, project: &Project) {
        egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER))
            .corner_radius(10.0).inner_margin(12.0).show(ui, |ui| {
                ui.set_min_width(175.0);
                ui.set_min_height(122.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 65.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 6.0, Color32::from_rgb(31, 43, 36));
                ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "▶",
                    FontId::proportional(23.0), GREEN);
                ui.add_space(7.0);
                ui.label(RichText::new(&project.name).strong().color(TEXT));
                ui.label(RichText::new(format!("{}  •  {}", project.resolution, project.updated)).size(11.0).color(MUTED));
            });
    }

    fn show_new_project_dialog(&mut self, ctx: &egui::Context) {
        if self.show_new_project {
            egui::Window::new("Criar novo projeto").collapsible(false).resizable(false)
                .default_width(360.0).show(ctx, |ui| {
                    ui.label(RichText::new("Nome do projeto").color(MUTED));
                    ui.add(egui::TextEdit::singleline(&mut self.project_name)
                        .desired_width(f32::INFINITY).margin(Vec2::new(10.0, 9.0)));
                    ui.add_space(10.0);
                    ui.label(RichText::new("Resolução inicial").color(MUTED));
                    egui::ComboBox::from_id_salt("project_resolution")
                        .selected_text(["720p HD", "1080p Full HD", "1440p QHD", "2160p 4K"][self.project_resolution])
                        .width(ui.available_width()).show_ui(ui, |ui| {
                            for (index, label) in ["720p HD", "1080p Full HD", "1440p QHD", "2160p 4K"].iter().enumerate() {
                                ui.selectable_value(&mut self.project_resolution, index, *label);
                            }
                        });
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if Self::quiet_button(ui, "Cancelar").clicked() { self.show_new_project = false; }
                        if Self::primary_button(ui, "Criar projeto").clicked() {
                            let name = self.project_name.trim();
                            if !name.is_empty() {
                                let resolutions = ["1280 × 720", "1920 × 1080", "2560 × 1440", "3840 × 2160"];
                                self.projects.insert(0, Project {
                                    name: name.to_owned(),
                                    resolution: resolutions[self.project_resolution].to_owned(),
                                    updated: "Agora".to_owned(),
                                });
                                self.page = Page::Projects;
                                self.notice = Some(format!("Projeto '{}' criado.", name));
                                self.show_new_project = false;
                                self.project_name = "Meu projeto".to_owned();
                            }
                        }
                    });
                });
        }
    }
}

impl eframe::App for MagoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("topbar").exact_height(62.0)
            .frame(egui::Frame::new().fill(Color32::from_rgb(20, 23, 23))
                .inner_margin(egui::Margin::symmetric(20, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("M").size(25.0).strong().color(GREEN));
                    ui.label(RichText::new("MAGO").size(18.0).strong().color(TEXT));
                    ui.label(RichText::new("EDITOR").size(11.0).color(MUTED));
                    ui.add_space(24.0);
                    ui.label(RichText::new("Estúdio criativo").size(12.0).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let _ = Self::quiet_button(ui, "⚙  Preferências");
                        ui.label(RichText::new("EARLY ACCESS  •  0.1.0").size(10.0).color(MUTED));
                    });
                });
            });

        egui::SidePanel::left("sidebar").exact_width(205.0).resizable(false)
            .frame(egui::Frame::new().fill(Color32::from_rgb(20, 23, 23))
                .inner_margin(egui::Margin::same(14)))
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.label(RichText::new("WORKSPACE").size(10.0).strong().color(MUTED));
                ui.add_space(9.0);
                if Self::sidebar_item(ui, "⌂   Início", self.page == Page::Home).clicked() { self.page = Page::Home; }
                if Self::sidebar_item(ui, "▤   Projetos", self.page == Page::Projects).clicked() { self.page = Page::Projects; }
                if Self::sidebar_item(ui, "✧   Modelos", self.page == Page::Templates).clicked() { self.page = Page::Templates; }
                ui.add_space(24.0);
                ui.label(RichText::new("BIBLIOTECA").size(10.0).strong().color(MUTED));
                ui.add_space(9.0);
                let _ = Self::sidebar_item(ui, "▧   Mídia", false);
                let _ = Self::sidebar_item(ui, "♫   Áudio", false);
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.separator();
                    ui.label(RichText::new("Leve por padrão.").size(12.0).color(GREEN));
                    ui.label(RichText::new("MAGO ENGINE").size(10.0).color(MUTED));
                });
            });

        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG)
            .inner_margin(egui::Margin::same(28))).show(ctx, |ui| {
            match self.page {
                Page::Home => {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Seu próximo projeto começa aqui.").size(27.0).strong().color(TEXT));
                            ui.label(RichText::new("Crie, edite e transforme ideias em vídeos.").size(14.0).color(MUTED));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if Self::primary_button(ui, "＋  Novo projeto").clicked() { self.show_new_project = true; }
                        });
                    });
                    ui.add_space(25.0);
                    egui::Frame::new().fill(Color32::from_rgb(23, 39, 30))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(42, 82, 57)))
                        .corner_radius(13.0).inner_margin(egui::Margin::same(20)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new("MAGO  •  CRIATIVIDADE SEM LIMITES").size(10.0).strong().color(GREEN));
                                    ui.add_space(7.0);
                                    ui.label(RichText::new("Toda a sua criatividade.\nEm um só lugar.").size(23.0).strong().color(TEXT));
                                    ui.add_space(7.0);
                                    ui.label(RichText::new("Uma experiência simples, com ferramentas prontas para crescer.").size(12.0).color(MUTED));
                                    ui.add_space(13.0);
                                    if Self::primary_button(ui, "Começar a editar  →").clicked() { self.show_new_project = true; }
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let (rect, _) = ui.allocate_exact_size(Vec2::new(150.0, 112.0), egui::Sense::hover());
                                    ui.painter().rect_filled(rect, 14.0, Color32::from_rgb(31, 68, 46));
                                    ui.painter().circle_filled(rect.center(), 35.0, GREEN_DARK);
                                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "▶", FontId::proportional(30.0), GREEN);
                                });
                            });
                        });
                    ui.add_space(28.0);
                    Self::section_title(ui, "Acesso rápido", "Comece com um projeto novo ou retome seu trabalho.");
                    ui.add_space(13.0);
                    ui.columns(3, |columns| {
                        let items = [
                            ("＋", "Novo projeto", "Comece do zero", "Criar"),
                            ("⇧", "Importar mídia", "Prepare seus arquivos", "Em breve"),
                            ("▦", "Modelos", "Explore ideias prontas", "Explorar"),
                        ];
                        for (index, col) in columns.iter_mut().enumerate() {
                            egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER))
                                .corner_radius(10.0).inner_margin(14.0).show(col, |ui| {
                                    ui.set_min_height(105.0);
                                    ui.label(RichText::new(items[index].0).size(22.0).color(GREEN));
                                    ui.label(RichText::new(items[index].1).strong().color(TEXT));
                                    ui.label(RichText::new(items[index].2).size(11.0).color(MUTED));
                                    ui.add_space(5.0);
                                    let response = ui.add(egui::Label::new(RichText::new(items[index].3).size(11.0).color(GREEN)).sense(egui::Sense::click()));
                                    if response.clicked() && index == 0 { self.show_new_project = true; }
                                    if response.clicked() && index == 2 { self.page = Page::Templates; }
                                    if response.clicked() && index == 1 { self.notice = Some("A importação de mídia será implementada na próxima etapa.".to_owned()); }
                                });
                        }
                    });
                    ui.add_space(28.0);
                    ui.horizontal(|ui| {
                        Self::section_title(ui, "Projetos recentes", "Seus trabalhos ficam organizados aqui.");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.link(RichText::new("Ver todos  →").color(GREEN)).clicked() { self.page = Page::Projects; }
                        });
                    });
                    ui.add_space(12.0);
                    if self.projects.is_empty() {
                        egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER))
                            .corner_radius(10.0).inner_margin(20.0).show(ui, |ui| {
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new("▤").size(27.0).color(MUTED));
                                    ui.label(RichText::new("Nenhum projeto por enquanto").strong().color(TEXT));
                                    ui.label(RichText::new("Seus projetos recentes aparecerão aqui.").size(12.0).color(MUTED));
                                });
                            });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            for project in self.projects.iter().take(3) { Self::project_card(ui, project); }
                        });
                    }
                }
                Page::Projects => {
                    ui.horizontal(|ui| {
                        Self::section_title(ui, "Seus projetos", "Todos os seus trabalhos em um só lugar.");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if Self::primary_button(ui, "＋  Novo projeto").clicked() { self.show_new_project = true; }
                        });
                    });
                    ui.add_space(20.0);
                    if self.projects.is_empty() {
                        ui.vertical_centered(|ui| {
                            ui.add_space(65.0);
                            ui.label(RichText::new("Ainda não há projetos").size(19.0).strong().color(TEXT));
                            ui.label(RichText::new("Crie seu primeiro projeto para começar.").color(MUTED));
                            ui.add_space(10.0);
                            if Self::primary_button(ui, "Criar primeiro projeto").clicked() { self.show_new_project = true; }
                        });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            for project in &self.projects { Self::project_card(ui, project); }
                        });
                    }
                }
                Page::Templates => {
                    Self::section_title(ui, "Modelos", "Pontos de partida rápidos para suas próximas criações.");
                    ui.add_space(20.0);
                    egui::Frame::new().fill(PANEL).stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(10.0).inner_margin(20.0).show(ui, |ui| {
                            ui.label(RichText::new("Modelos criativos estão chegando").strong().color(TEXT));
                            ui.label(RichText::new("Estamos preparando uma biblioteca leve de projetos e estilos reutilizáveis.").color(MUTED));
                        });
                }
            }
            if let Some(message) = &self.notice {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(message).size(12.0).color(GREEN));
                    if ui.small_button("×").clicked() { self.notice = None; }
                });
            }
        });
        self.show_new_project_dialog(ctx);
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Mago Editor")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native("Mago Editor", options, Box::new(|cc| Ok(Box::new(MagoApp::new(cc)))))
}
