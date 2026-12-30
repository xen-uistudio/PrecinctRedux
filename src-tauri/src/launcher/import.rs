//! Holt die Spieldateien aus einem CD-Abbild, einer ZIP oder einem Ordner. Jede Fassung bekommt
//! einen eigenen Ordner; Spielstände und Einstellungen darin bleiben immer erhalten.

use crate::{archive::{self, Archive}, image, lang::tr};
use std::{fs, io::{self, Write}, path::{Path, PathBuf}};

const EXE: &str = "FCopLAPD.exe";
/// Ohne diese läuft das Spiel nicht.
const MISSIONS: [&str; 16] = ["GLBLDATA", "CONFT", "HK", "JOKE", "LAX1", "LAX2", "M1A1", "M2C", "M3A", "M3B", "M4A1", "MP", "OV", "OVMP", "SLIM", "UN"];
/// Gehört dem Spieler: nur übernehmen, wo es noch fehlt.
const OWN: [&str; 4] = ["save.cfg", "autosave.cfg", "registry.txt", "controls.txt"];

/// Zählt mit, wie viel geschrieben ist.
struct Counted<'a> { to: fs::File, done: &'a mut u64, tell: &'a mut dyn FnMut(u64) }

impl Write for Counted<'_> {
    fn write(&mut self, d: &[u8]) -> io::Result<usize> {
        let n = self.to.write(d)?;
        *self.done += n as u64;
        (self.tell)(*self.done);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> { self.to.flush() }
}

/// Der angefangene Import; verschwindet am Ende in jedem Fall wieder.
struct Work(PathBuf);
impl Drop for Work {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn is(a: &str, b: &str) -> bool { a.eq_ignore_ascii_case(b) }
fn within(dir: &str, name: &str) -> String { if dir.is_empty() { name.into() } else { format!("{dir}/{name}") } }
fn harmless(name: &str) -> bool { !name.starts_with('.') && name.chars().all(|c| c.is_ascii_alphanumeric() || "_-. ".contains(c)) }

/// Der Ordner im Archiv, in dem das Spiel liegt.
fn game(a: &Archive) -> Option<String> {
    let dirs = |name: &str| a.entries.iter().map(|e| e.split()).filter(|e| is(e.1, name)).map(|e| e.0.to_string()).collect::<Vec<_>>();
    let data = dirs("febmp.bin");
    dirs(EXE).into_iter().find(|d| data.iter().any(|x| is(x, d)))
}

/// Importiert nach `root`\<Fassung>\FCopLAPD und liefert diesen Ordner. `tell` bekommt erledigte und gesamte Byte.
pub fn run(from: &Path, root: &Path, tell: &mut dyn FnMut(u64, u64)) -> Result<PathBuf, String> {
    let text = |e: io::Error| format!("{} {e}", tr("Der Import ist fehlgeschlagen:"));
    let work = Work(root.join("import.teil"));
    let _ = fs::remove_dir_all(&work.0); // Rest eines abgebrochenen Imports
    fs::create_dir_all(&work.0).map_err(text)?;

    let mut a = archive::open(from).map_err(|e| e.to_string())?;
    if game(&a).is_none() {
        // ein Abbild in einer ZIP oder in einem Ordner
        let inner = a.entries.iter().enumerate().filter(|(_, e)| [".iso", ".bin", ".img", ".zip"].iter().any(|x| e.path.to_ascii_lowercase().ends_with(x))).max_by_key(|(_, e)| e.size).map(|(i, e)| (i, e.size));
        if let Some((i, size)) = inner {
            let file = work.0.join("abbild");
            let mut done = 0;
            a.copy(i, &mut Counted { to: fs::File::create(&file).map_err(text)?, done: &mut done, tell: &mut |n| tell(n, size) }).map_err(text)?;
            a = archive::open(&file).map_err(|e| e.to_string())?;
        }
    }
    let base = game(&a).ok_or(tr("Darin ist kein Future Cop: L.A.P.D. zu finden (FCopLAPD.exe und febmp.bin fehlen)."))?;
    let up = base.rsplit_once('/').map_or("", |b| b.0).to_string();

    let mut exe = vec![];
    let at = a.entries.iter().position(|e| is(&e.path, &within(&base, EXE))).ok_or(tr("FCopLAPD.exe fehlt."))?;
    if a.entries[at].size > 4 << 20 { return Err(tr("Diese Fassung von FCopLAPD.exe wird nicht unterstützt.").into()); }
    a.copy(at, &mut exe).map_err(text)?;
    let version = image::name(&exe)?;
    let target = root.join(version);

    // was wohin kommt; bei gleichem Namen gewinnt der erste Fundort
    let mut plan: Vec<(usize, String)> = vec![];
    let places = [
        (base.clone(), "FCopLAPD"), (within(&base, "missions"), "FCopLAPD/missions"), (within(&up, "missions"), "FCopLAPD/missions"),
        (within(&up, "video"), "Video"), (within(&base, "video"), "Video"),
    ];
    for (k, (dir, to)) in places.iter().enumerate() {
        for (i, e) in a.entries.iter().enumerate() {
            let (d, name) = e.split();
            if !is(d, dir) || e.size == 0 || !harmless(name) { continue; }
            let own = OWN.iter().any(|n| is(n, name));
            let wanted = match k {
                0 => is(name, EXE) || is(name, "febmp.bin") || own && !target.join(to).join(name).exists(),
                1 | 2 => MISSIONS.iter().any(|n| is(n, name)) || name.to_ascii_lowercase().ends_with(".bmp"),
                _ => name.to_ascii_lowercase().ends_with(".mpg"),
            };
            let to = format!("{to}/{}", if is(name, EXE) { EXE } else { name });
            if wanted && !plan.iter().any(|p| is(&p.1, &to)) { plan.push((i, to)); }
        }
    }
    let missing: Vec<&str> = MISSIONS.into_iter().filter(|m| !plan.iter().any(|p| is(&p.1, &format!("FCopLAPD/missions/{m}")))).collect();
    if !missing.is_empty() { return Err(format!("{} {}", tr("Die Spieldaten sind unvollständig. Es fehlt:"), missing.join(", "))); }

    let new = work.0.join("neu");
    let total: u64 = plan.iter().map(|p| a.entries[p.0].size).sum();
    let mut done = 0;
    for (i, to) in &plan {
        let file = new.join(to);
        fs::create_dir_all(file.parent().unwrap()).map_err(text)?;
        a.copy(*i, &mut Counted { to: fs::File::create(&file).map_err(text)?, done: &mut done, tell: &mut |n| tell(n, total) }).map_err(|e| format!("{} {e} ({to})", tr("Der Import ist fehlgeschlagen:")))?;
    }
    // erst jetzt, wo alles vollständig da ist, kommt es an seinen Platz
    for (_, to) in &plan {
        let file = target.join(to);
        fs::create_dir_all(file.parent().unwrap()).map_err(text)?;
        fs::rename(new.join(to), file).map_err(text)?;
    }
    Ok(target.join("FCopLAPD"))
}

/// Die importierten Fassungen.
pub fn installed(root: &Path) -> Vec<PathBuf> {
    let mut all: Vec<_> = fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path().join("FCopLAPD")).filter(|d| d.join(EXE).is_file()).collect();
    all.sort();
    all
}
