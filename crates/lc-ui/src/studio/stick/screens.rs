//! The two stick makers on screen: a show stick for the console, and a Zcenery Live stick.

use super::{Fetch, image_places, newest_image, ready};
use crate::App;
use crate::studio::problems::problems;
use eframe::egui::{self, RichText, Ui};
use lc_engine::{Engine, tr, trf};
use lc_io::live::Kind;
use lc_io::stick::{self, Disk};
use lc_widgets::theme::{self, AMBER, BRAND, CUE, PROG};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{TryRecvError, channel};
use std::time::{Duration, Instant};

impl App {
    pub(crate) fn stick_ui(&mut self, ui: &mut Ui, engine: &mut Engine) {
        self.head(ui, tr("Set up Zcenery Live"));
        self.stick_kind_picker(ui);
        let kind = self.sui.stick.kind;
        ui.label(theme::dim(what_it_makes(kind)));
        if self.sui.stick.running.is_some() {
            self.stick_progress(ui);
            return;
        }
        self.last_stick_result(ui);
        ui.add_space(8.0);
        step_heading(ui, tr("1  The show"));
        let errors = show_problems(ui, engine);
        self.stick_changes(ui, engine);
        ui.add_space(10.0);
        step_heading(ui, tr("2  Zcenery Live, the console software"));
        self.live_ui(ui);
        let image = PathBuf::from(self.sui.stick.image.trim());
        ui.add_space(10.0);
        step_heading(
            ui,
            match kind {
                Kind::Pc => tr("3  The USB stick"),
                Kind::Pi5 => tr("3  The SD card"),
            },
        );
        let disk = self.disk_picker(ui);
        if let Some(disk) = &disk {
            ui.add_space(10.0);
            step_heading(ui, tr("4  Erase it"));
            self.erase_confirmation(ui, disk);
        }
        ui.add_space(12.0);
        let is_ready = ready(errors, &image, disk.as_ref(), &self.sui.stick.confirm);
        if write_button(ui, kind, is_ready).clicked()
            && let Some(disk) = disk
        {
            self.start_stick(engine, image, disk);
        }
    }

    /// Computer or Raspberry Pi; not while a download or a write is going.
    fn stick_kind_picker(&mut self, ui: &mut Ui) {
        let stick = &self.sui.stick;
        if stick.running.is_some() || stick.fetch.is_some() {
            return;
        }
        let kinds = [
            (Kind::Pc, tr("Computer: USB stick"), BRAND),
            (Kind::Pi5, tr("Raspberry Pi 5: SD card"), BRAND),
        ];
        if let Some(picked) = theme::segmented(ui, &kinds, stick.kind) {
            self.set_stick_kind(picked);
        }
    }

    /// How the last write ended, when there was one.
    fn last_stick_result(&self, ui: &mut Ui) {
        let Some((went_well, text)) = &self.sui.stick.result else {
            return;
        };
        let colour = if *went_well { CUE } else { PROG };
        ui.add_space(8.0);
        ui.label(RichText::new(text).color(colour).strong());
        ui.add_space(8.0);
    }

    /// Step 3: the disks that can be written, looked up again every two seconds. Gives the
    /// one that is picked.
    fn disk_picker(&mut self, ui: &mut Ui) -> Option<Disk> {
        self.look_for_disks();
        let stick = &mut self.sui.stick;
        if stick.disks.is_empty() {
            let ask = match stick.kind {
                Kind::Pc => tr("Plug in a USB stick (8 GB or more)"),
                Kind::Pi5 => {
                    tr("Put an SD card (16 GB or more) in the card slot or a USB card reader")
                }
            };
            ui.label(RichText::new(ask).color(AMBER));
        }
        for disk in &stick.disks {
            let is_picked = stick.pick.as_deref() == Some(disk.path.as_str());
            let name = format!("{}   {}", disk.label(), disk.short());
            if ui.radio(is_picked, name).clicked() {
                stick.pick = Some(disk.path.clone());
                stick.confirm.clear();
            }
        }
        let picked = stick.pick.as_ref()?;
        stick
            .disks
            .iter()
            .find(|disk| &disk.path == picked)
            .cloned()
    }

    /// A single disk is picked without asking.
    fn look_for_disks(&mut self) {
        let stick = &mut self.sui.stick;
        let is_fresh = stick
            .looked
            .is_some_and(|at| at.elapsed() <= Duration::from_secs(2));
        if is_fresh {
            return;
        }
        stick.disks = stick::list();
        stick.looked = Some(Instant::now());
        if let [only] = stick.disks.as_slice() {
            stick.pick = Some(only.path.clone());
        }
    }

    /// Step 4: the disk's short name has to be typed before it is erased.
    fn erase_confirmation(&mut self, ui: &mut Ui, disk: &Disk) {
        ui.label(trf(
            "Everything on {} will be erased. The shows on it are copied to this computer first.",
            &[&disk.label()],
        ));
        ui.horizontal(|ui| {
            ui.label(trf("Type {} to go on:", &[&disk.short()]));
            ui.add(egui::TextEdit::singleline(&mut self.sui.stick.confirm).desired_width(160.0));
        });
    }

    /// Step 2: download the newest Zcenery Live (checked), or give an image by hand.
    fn live_ui(&mut self, ui: &mut Ui) {
        self.take_download_answer(ui);
        if let Some(fetch) = &self.sui.stick.fetch {
            download_progress(ui, fetch);
            return;
        }
        let kind = self.sui.stick.kind;
        let image = PathBuf::from(self.sui.stick.image.trim());
        let image_size = std::fs::metadata(&image)
            .ok()
            .filter(std::fs::Metadata::is_file)
            .map(|file| file.len());
        ui.horizontal_wrapped(|ui| {
            if download_button(ui, image_size.is_some()).clicked() {
                self.sui.stick.fetch_error = None;
                self.sui.stick.fetch = Some(Fetch::start(self.store.root().join("live"), kind));
            }
            image_state(ui, kind, &image, image_size);
        });
        if let Some(error) = &self.sui.stick.fetch_error {
            ui.label(RichText::new(error).color(PROG));
        }
        self.image_by_hand(ui);
    }

    /// Takes the image, or the reason it failed, once the download has ended.
    fn take_download_answer(&mut self, ui: &Ui) {
        let stick = &mut self.sui.stick;
        let Some(fetch) = &stick.fetch else {
            return;
        };
        match fetch.answer.try_recv() {
            Ok(Ok(path)) => {
                stick.image = path.display().to_string();
                stick.fetch = None;
            }
            Ok(Err(error)) => {
                stick.fetch_error = Some(error);
                stick.fetch = None;
            }
            Err(TryRecvError::Disconnected) => stick.fetch = None,
            Err(TryRecvError::Empty) => ui.ctx().request_repaint_after(Duration::from_millis(200)),
        }
    }

    /// For who has the image already: its path, or Find to look in the usual folders.
    fn image_by_hand(&mut self, ui: &mut Ui) {
        let kind = self.sui.stick.kind;
        egui::CollapsingHeader::new(theme::dim(tr("Use an image file instead")))
            .id_salt("live-by-hand")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.sui.stick.image).desired_width(420.0),
                    );
                    if ui.button(tr("Find")).clicked()
                        && let Some(image) = newest_image(kind, &image_places(self.store.root()))
                    {
                        self.sui.stick.image = image.display().to_string();
                    }
                });
            });
    }
}

impl Fetch {
    /// Starts downloading the newest Zcenery Live into `folder`, on its own thread.
    fn start(folder: PathBuf, kind: Kind) -> Self {
        let done = Arc::new(AtomicU64::new(0));
        let total = Arc::new(AtomicU64::new(0));
        let (send, answer) = channel();
        let (done_so_far, size) = (Arc::clone(&done), Arc::clone(&total));
        std::thread::spawn(move || {
            let result = lc_io::live::fetch(&folder, kind, &mut |bytes, of_bytes| {
                done_so_far.store(bytes, Ordering::Relaxed);
                size.store(of_bytes, Ordering::Relaxed);
            });
            let _ = send.send(result);
        });
        Self {
            done,
            total,
            answer,
        }
    }
}

fn step_heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).strong().color(BRAND));
}

fn what_it_makes(kind: Kind) -> &'static str {
    match kind {
        Kind::Pc => {
            tr("A stick that starts any 64-bit laptop as a Zcenery console, with this show on it.")
        }
        Kind::Pi5 => tr(
            "An SD card that starts a Raspberry Pi 5 as a Zcenery console, with this show on it. Put the card in the Pi, plug in the screens and the DMX interface, and switch it on.",
        ),
    }
}

/// Step 1: whether the show can go on a stick. Gives the number of errors that stop it.
fn show_problems(ui: &mut Ui, engine: &Engine) -> usize {
    let all = problems(&engine.show);
    let errors: Vec<_> = all.iter().filter(|problem| problem.error).collect();
    if errors.is_empty() {
        ui.label(RichText::new(trf("✓ {} is ready", &[&engine.show.name])).color(CUE));
    } else {
        let ask = tr("Fix these first: the console would play them wrong");
        ui.label(RichText::new(ask).color(PROG));
        for problem in &errors {
            ui.label(RichText::new(format!("✖  {}", problem.text)).color(PROG));
        }
    }
    let warnings = all.len() - errors.len();
    if warnings > 0 {
        ui.label(RichText::new(trf("{} warnings: see Problems", &[&warnings])).color(AMBER));
    }
    errors.len()
}

fn write_button(ui: &mut Ui, kind: Kind, is_ready: bool) -> egui::Response {
    let name = match kind {
        Kind::Pc => tr("Write the stick"),
        Kind::Pi5 => tr("Write the SD card"),
    };
    ui.add_enabled(is_ready, egui::Button::new(RichText::new(name).strong()))
        .on_hover_text(tr(
            "Studio asks for your computer's password: writing a whole stick needs it",
        ))
}

/// How far the download is, as a bar.
fn download_progress(ui: &mut Ui, fetch: &Fetch) {
    let done = fetch.done.load(Ordering::Relaxed);
    let total = fetch.total.load(Ordering::Relaxed);
    #[expect(clippy::cast_precision_loss, reason = "a progress bar")]
    let part = if total > 0 {
        done as f32 / total as f32
    } else {
        0.0
    };
    let text = if total > 0 {
        trf(
            "Downloading Zcenery Live: {} of {}",
            &[&stick::size_text(done), &stick::size_text(total)],
        )
    } else {
        tr("Looking for the newest Zcenery Live…").to_owned()
    };
    ui.add(egui::ProgressBar::new(part.min(1.0)).text(text));
    ui.label(theme::dim(tr(
        "It is checked against Zcenery's list of downloads before it is used, and kept for the next stick.",
    )));
}

fn download_button(ui: &mut Ui, has_an_image: bool) -> egui::Response {
    let name = if has_an_image {
        tr("Get the newest Zcenery Live")
    } else {
        tr("Download Zcenery Live")
    };
    ui.button(RichText::new(name).strong().color(CUE))
        .on_hover_text(tr(
            "From Zcenery's downloads; Studio checks it and keeps it for the next stick",
        ))
}

/// The image that is there with its size, or that Studio still has to download it.
fn image_state(ui: &mut Ui, kind: Kind, image: &std::path::Path, size: Option<u64>) {
    let Some(size) = size else {
        let to_download = match kind {
            Kind::Pc => tr("Studio downloads it for you (about 800 MB, once)"),
            Kind::Pi5 => tr("Studio downloads it for you (about 1 GB, once)"),
        };
        ui.label(RichText::new(to_download).color(AMBER));
        return;
    };
    let file_name = image
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    ui.label(theme::dim(trf(
        "✓ {} ({})",
        &[&file_name, &stick::size_text(size)],
    )));
}
