// app.rs
// The window: all buttons, text boxes and what happens when you click them.

use eframe::egui;
use std::path::{Path, PathBuf};

use crate::cosine::cosine_similarity;
use crate::db::{self, Config, Resume};
use crate::glove::{self, Glove};
use crate::text;
use crate::tfidf;

#[derive(PartialEq)]
enum Tab {
    Add,
    Search,
    All,
    Settings,
}

struct SearchResult {
    index: usize, // position in app.resumes
    tfidf_score: f64,
    glove_score: f64,
    total_score: f64,
}

pub struct ResumeApp {
    config: Config,
    resumes: Vec<Resume>,
    glove: Option<Glove>,
    tab: Tab,
    message: String, // shown at the bottom of the window

    // "Add" tab
    picked_file: String,
    company: String,
    role: String,
    details: String,

    // "Search" tab
    query: String,
    results: Vec<SearchResult>,
}

impl ResumeApp {
    pub fn new() -> Self {
        let config = db::load_config();
        let mut app = ResumeApp {
            config,
            resumes: Vec::new(),
            glove: None,
            tab: Tab::Add,
            message: String::new(),
            picked_file: String::new(),
            company: String::new(),
            role: String::new(),
            details: String::new(),
            query: String::new(),
            results: Vec::new(),
        };

        if !app.config.storage_folder.is_empty() {
            app.resumes = db::load_resumes(&app.config.storage_folder);
        }
        if !app.config.glove_path.is_empty() {
            let path = app.config.glove_path.clone();
            app.load_glove_file(&path);
        }
        app
    }

    // ---------- actions ----------

    fn choose_storage_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            self.config.storage_folder = folder.to_string_lossy().to_string();
            match db::save_config(&self.config) {
                Ok(_) => self.message = "Storage folder saved.".to_string(),
                Err(e) => self.message = format!("Could not save settings: {e}"),
            }
            self.resumes = db::load_resumes(&self.config.storage_folder);
            self.results.clear();
        }
    }

    fn load_glove_file(&mut self, path: &str) {
        match glove::load_glove(path) {
            Ok(g) => {
                self.message = format!("GloVe loaded: {} words, {} dimensions.", g.vectors.len(), g.dim);
                self.glove = Some(g);
                self.update_glove_embeddings();
            }
            Err(e) => {
                self.message = e;
                self.glove = None;
            }
        }
    }

    // Makes sure every saved resume has a GloVe embedding of the right size.
    // (Needed for resumes added before GloVe was set, or after switching files.)
    fn update_glove_embeddings(&mut self) {
        let glove = match &self.glove {
            Some(g) => g,
            None => return,
        };
        let mut changed = false;
        for resume in self.resumes.iter_mut() {
            if resume.glove.len() != glove.dim {
                resume.glove = glove::embed(glove, &resume.word_counts);
                changed = true;
            }
        }
        if changed {
            let _ = db::save_resumes(&self.config.storage_folder, &self.resumes);
        }
    }

    fn add_resume(&mut self) {
        if self.picked_file.is_empty() {
            self.message = "Please choose a resume file first.".to_string();
            return;
        }
        if self.company.trim().is_empty() {
            self.message = "Please enter the company name.".to_string();
            return;
        }

        // 1. Read the text from the file
        let resume_text = match text::extract_text(&self.picked_file) {
            Ok(t) => t,
            Err(e) => {
                self.message = e;
                return;
            }
        };

        // 2. Count the words (resume text + the metadata the user typed)
        let all_text = format!("{} {} {} {}", resume_text, self.company, self.role, self.details);
        let words = text::tokenize(&all_text);
        let word_counts = text::count_words(&words);

        // 3. GloVe embedding (only if GloVe is loaded)
        let glove_vector = match &self.glove {
            Some(g) => glove::embed(g, &word_counts),
            None => Vec::new(),
        };

        // 4. Copy the file into the storage folder with a nice name
        let mut next_id = 1;
        for r in &self.resumes {
            if r.id >= next_id {
                next_id = r.id + 1;
            }
        }
        let extension = Path::new(&self.picked_file)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("pdf")
            .to_lowercase();
        let file_name = db::make_file_name(&self.company, &self.role, next_id, &extension);
        let destination = PathBuf::from(&self.config.storage_folder).join(&file_name);
        if let Err(e) = std::fs::copy(&self.picked_file, &destination) {
            self.message = format!("Could not copy file: {e}");
            return;
        }

        // 5. Save
        self.resumes.push(Resume {
            id: next_id,
            company: self.company.trim().to_string(),
            role: self.role.trim().to_string(),
            details: self.details.trim().to_string(),
            file_name: file_name.clone(),
            word_counts,
            glove: glove_vector,
        });
        match db::save_resumes(&self.config.storage_folder, &self.resumes) {
            Ok(_) => self.message = format!("Saved as {file_name}"),
            Err(e) => self.message = format!("Could not save database: {e}"),
        }

        // Clear the form
        self.picked_file.clear();
        self.company.clear();
        self.role.clear();
        self.details.clear();
        self.results.clear();
    }

    fn search(&mut self) {
        self.results.clear();
        let query_words = text::tokenize(&self.query);
        if query_words.is_empty() {
            self.message = "Type something to search.".to_string();
            return;
        }
        if self.resumes.is_empty() {
            self.message = "No resumes saved yet.".to_string();
            return;
        }
        let query_counts = text::count_words(&query_words);

        // TF-IDF: idf is computed from all saved resumes
        let mut all_counts = Vec::new();
        for r in &self.resumes {
            all_counts.push(&r.word_counts);
        }
        let idf = tfidf::compute_idf(&all_counts);
        let query_tfidf = tfidf::tfidf_vector(&query_counts, &idf);

        // GloVe query embedding
        let query_glove = match &self.glove {
            Some(g) => glove::embed(g, &query_counts),
            None => Vec::new(),
        };

        for (index, resume) in self.resumes.iter().enumerate() {
            let resume_tfidf = tfidf::tfidf_vector(&resume.word_counts, &idf);
            let tfidf_score = tfidf::sparse_cosine(&query_tfidf, &resume_tfidf);

            let mut glove_score = 0.0;
            if !query_glove.is_empty() && query_glove.len() == resume.glove.len() {
                glove_score = cosine_similarity(&query_glove, &resume.glove).unwrap_or(0.0);
            }

            // With GloVe: half exact words (TF-IDF), half meaning (GloVe).
            let total_score = if self.glove.is_some() {
                0.5 * tfidf_score + 0.5 * glove_score
            } else {
                tfidf_score
            };

            self.results.push(SearchResult { index, tfidf_score, glove_score, total_score });
        }

        // Best match first
        self.results.sort_by(|a, b| b.total_score.total_cmp(&a.total_score));
        self.message = format!("Found {} resumes.", self.results.len());
    }

    fn delete_resume(&mut self, index: usize) {
        let resume = self.resumes.remove(index);
        let path = PathBuf::from(&self.config.storage_folder).join(&resume.file_name);
        let _ = std::fs::remove_file(path);
        let _ = db::save_resumes(&self.config.storage_folder, &self.resumes);
        self.results.clear();
        self.message = format!("Deleted {}", resume.file_name);
    }

    fn open_resume(&mut self, index: usize) {
        let path = PathBuf::from(&self.config.storage_folder).join(&self.resumes[index].file_name);
        if let Err(e) = open::that(path) {
            self.message = format!("Could not open file: {e}");
        }
    }

    // ---------- screens ----------

    fn setup_screen(&mut self, ui: &mut egui::Ui) {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.heading("Welcome to ResumeDB");
            ui.add_space(10.0);
            ui.label("First, choose a folder where your resumes will be stored.");
            ui.add_space(10.0);
            if ui.button("Choose folder...").clicked() {
                self.choose_storage_folder();
            }
        });
    }

    fn add_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Add a resume");
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            if ui.button("Choose file (.pdf / .txt)...").clicked() {
                if let Some(file) = rfd::FileDialog::new()
                    .add_filter("Resume", &["pdf", "txt"])
                    .pick_file()
                {
                    self.picked_file = file.to_string_lossy().to_string();
                }
            }
            if self.picked_file.is_empty() {
                ui.label("No file chosen");
            } else {
                ui.label(&self.picked_file);
            }
        });
        ui.add_space(8.0);

        egui::Grid::new("add_form").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
            ui.label("Company *");
            ui.add(egui::TextEdit::singleline(&mut self.company).hint_text("e.g. Google").desired_width(400.0));
            ui.end_row();

            ui.label("Role");
            ui.add(egui::TextEdit::singleline(&mut self.role).hint_text("e.g. Backend Developer").desired_width(400.0));
            ui.end_row();

            ui.label("What it has");
            ui.add(
                egui::TextEdit::multiline(&mut self.details)
                    .hint_text("e.g. Rust, Docker, ML project, internship at XYZ")
                    .desired_width(400.0)
                    .desired_rows(4),
            );
            ui.end_row();
        });

        ui.add_space(8.0);
        if ui.button("Save resume").clicked() {
            self.add_resume();
        }
    }

    fn search_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Search resumes");
        if self.glove.is_none() {
            ui.label("Using TF-IDF only. Load a GloVe file in Settings for meaning-based search.");
        }
        ui.add_space(8.0);

        let mut do_search = false;
        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("e.g. rust backend developer with docker")
                    .desired_width(450.0),
            );
            if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                do_search = true;
            }
            if ui.button("Search").clicked() {
                do_search = true;
            }
        });
        if do_search {
            self.search();
        }
        ui.add_space(8.0);

        let mut open_index = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (rank, result) in self.results.iter().enumerate() {
                let resume = &self.resumes[result.index];
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.strong(format!("#{}  {} - {}", rank + 1, resume.company, resume.role));
                        if ui.button("Open").clicked() {
                            open_index = Some(result.index);
                        }
                    });
                    ui.label(format!(
                        "Score: {:.3}   (TF-IDF {:.3}, GloVe {:.3})",
                        result.total_score, result.tfidf_score, result.glove_score
                    ));
                    if !resume.details.is_empty() {
                        ui.label(&resume.details);
                    }
                    ui.small(&resume.file_name);
                });
            }
        });
        if let Some(i) = open_index {
            self.open_resume(i);
        }
    }

    fn all_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading(format!("All resumes ({})", self.resumes.len()));
        ui.add_space(8.0);

        let mut open_index = None;
        let mut delete_index = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (index, resume) in self.resumes.iter().enumerate() {
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.strong(format!("{} - {}", resume.company, resume.role));
                        if ui.button("Open").clicked() {
                            open_index = Some(index);
                        }
                        if ui.button("Delete").clicked() {
                            delete_index = Some(index);
                        }
                    });
                    if !resume.details.is_empty() {
                        ui.label(&resume.details);
                    }
                    ui.small(&resume.file_name);
                });
            }
        });

        // Done after the loop, because we can't change the list while looping over it
        if let Some(i) = open_index {
            self.open_resume(i);
        }
        if let Some(i) = delete_index {
            self.delete_resume(i);
        }
    }

    fn settings_screen(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.add_space(8.0);

        ui.label(format!("Storage folder: {}", self.config.storage_folder));
        ui.horizontal(|ui| {
            if ui.button("Change folder...").clicked() {
                self.choose_storage_folder();
            }
            if ui.button("Open folder").clicked() {
                let _ = open::that(&self.config.storage_folder);
            }
        });
        ui.add_space(16.0);

        ui.label("GloVe file (optional, for meaning-based search):");
        if self.config.glove_path.is_empty() {
            ui.label("Not set");
        } else {
            ui.label(&self.config.glove_path);
        }
        match &self.glove {
            Some(g) => ui.label(format!("Loaded: {} words, {} dimensions", g.vectors.len(), g.dim)),
            None => ui.label("Not loaded"),
        };
        ui.horizontal(|ui| {
            if ui.button("Choose GloVe .txt file...").clicked() {
                if let Some(file) = rfd::FileDialog::new().add_filter("GloVe", &["txt"]).pick_file() {
                    let path = file.to_string_lossy().to_string();
                    self.load_glove_file(&path);
                    if self.glove.is_some() {
                        self.config.glove_path = path;
                        let _ = db::save_config(&self.config);
                    }
                }
            }
            if self.glove.is_some() && ui.button("Remove GloVe").clicked() {
                self.glove = None;
                self.config.glove_path.clear();
                let _ = db::save_config(&self.config);
                self.message = "GloVe removed. Using TF-IDF only.".to_string();
            }
        });
        ui.small("Tip: glove.6B.50d.txt works well. Loading takes a few seconds.");
    }
}

impl eframe::App for ResumeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // First time: ask for the storage folder
        if self.config.storage_folder.is_empty() {
            egui::CentralPanel::default().show(ui, |ui| {
                self.setup_screen(ui);
            });
            return;
        }

        egui::Panel::top("tabs").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Add, "Add Resume");
                ui.selectable_value(&mut self.tab, Tab::Search, "Search");
                ui.selectable_value(&mut self.tab, Tab::All, "All Resumes");
                ui.selectable_value(&mut self.tab, Tab::Settings, "Settings");
            });
        });

        egui::Panel::bottom("status").show(ui, |ui| {
            ui.label(&self.message);
        });

        egui::CentralPanel::default().show(ui, |ui| match self.tab {
            Tab::Add => self.add_screen(ui),
            Tab::Search => self.search_screen(ui),
            Tab::All => self.all_screen(ui),
            Tab::Settings => self.settings_screen(ui),
        });
    }
}
