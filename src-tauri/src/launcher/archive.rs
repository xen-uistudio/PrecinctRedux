//! Liest CD-Abbilder (ISO 9660 und UDF, auch roh als BIN), ZIP-Dateien und Ordner: eine Liste von
//! Dateien, die sich einzeln herausholen lassen.

use std::{fs::File, io::{self, Read, Seek, SeekFrom, Write}, path::{Path, PathBuf}};

const SECTOR: usize = 2048;
/// Mehr hat keine Spiel-CD; schützt vor kaputten Abbildern und davor, ganze Laufwerke zu lesen.
const MOST: usize = 20_000;
const DEEPEST: usize = 8;

enum Place {
    File(PathBuf),
    /// Erster Sektor und Länge in Byte.
    Sectors(Vec<(u32, u64)>),
    Bytes(Vec<u8>),
    /// Kopf der Datei in der ZIP, gepackte Größe, Verfahren, Prüfsumme.
    Packed(u64, u64, u16, u32),
}

pub struct Entry {
    /// Ab dem obersten Ordner, mit / getrennt.
    pub path: String,
    pub size: u64,
    place: Place,
}

impl Entry {
    /// Ordner und Name.
    pub fn split(&self) -> (&str, &str) {
        self.path.rsplit_once('/').unwrap_or(("", &self.path))
    }
}

pub struct Archive {
    pub entries: Vec<Entry>,
    file: Option<File>,
    /// Abstand der Sektoren und wo darin die Daten beginnen.
    layout: (usize, usize),
}

fn bad(text: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, crate::lang::tr(text))
}
fn bytes<const N: usize>(d: &[u8], at: usize) -> io::Result<[u8; N]> {
    d.get(at..at + N).map(|s| s.try_into().unwrap()).ok_or_else(|| bad("Die Datei ist beschädigt oder unvollständig."))
}
fn u16_at(d: &[u8], at: usize) -> io::Result<u16> { Ok(u16::from_le_bytes(bytes(d, at)?)) }
fn u32_at(d: &[u8], at: usize) -> io::Result<u32> { Ok(u32::from_le_bytes(bytes(d, at)?)) }
fn part(d: &[u8], at: usize, n: usize) -> io::Result<&[u8]> {
    at.checked_add(n).and_then(|end| d.get(at..end)).ok_or_else(|| bad("Die Datei ist beschädigt oder unvollständig."))
}

pub fn open(path: &Path) -> io::Result<Archive> {
    if path.is_dir() { return folder(path); }
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("cue")) { return open(&track(path)?); }
    let mut file = File::open(path)?;
    let mut head = [0; 16];
    file.read_exact(&mut head).map_err(|_| bad("Die Datei ist leer."))?;
    let raw = head[0] == 0 && head[1..11] == [255; 10] && head[11] == 0;
    let mut a = Archive { entries: vec![], file: Some(file), layout: (SECTOR, 0) };
    if &head[..2] == b"PK" {
        a.zip()?;
        return Ok(a);
    }
    if raw {
        // mit oder ohne die 96 Byte Unterkanal; Modus 2 hat einen längeren Kopf
        let next = a.at(2352, 12)?;
        a.layout = (if next[1..11] == [255; 10] { 2352 } else { 2448 }, if head[15] == 2 { 24 } else { 16 });
    }
    match a.sectors(16, 1) {
        Ok(d) if &d[1..6] == b"CD001" => a.iso(&d)?,
        Ok(_) => a.udf().map_err(|e| if a.entries.is_empty() { bad("Das ist kein lesbares CD-Abbild und keine ZIP-Datei.") } else { e })?,
        Err(_) => return Err(bad("Das ist kein lesbares CD-Abbild und keine ZIP-Datei.")),
    }
    Ok(a)
}

/// Die erste Spur aus einer CUE-Datei.
fn track(cue: &Path) -> io::Result<PathBuf> {
    let text = String::from_utf8_lossy(&std::fs::read(cue)?).into_owned();
    let line = text.lines().map(str::trim).find_map(|l| l.strip_prefix("FILE ")).ok_or_else(|| bad("In der CUE-Datei steht kein Abbild."))?;
    let name = if line.starts_with('"') { line.split('"').nth(1).unwrap_or("") } else { line.split(' ').next().unwrap_or("") };
    // nur neben der CUE-Datei, und nicht wieder eine
    let name = Path::new(name).file_name().filter(|n| !n.to_string_lossy().to_ascii_lowercase().ends_with(".cue")).ok_or_else(|| bad("In der CUE-Datei steht kein Abbild."))?;
    Ok(cue.with_file_name(name))
}

fn folder(root: &Path) -> io::Result<Archive> {
    let mut entries = vec![];
    let mut open = vec![(root.to_path_buf(), String::new(), 0)];
    while let Some((dir, before, depth)) = open.pop() {
        let list = match std::fs::read_dir(&dir) { Ok(l) => l, Err(e) if depth == 0 => return Err(e), Err(_) => continue };
        for e in list.flatten() {
            let Ok(kind) = e.file_type() else { continue };
            let path = format!("{before}{}", e.file_name().to_string_lossy());
            if kind.is_dir() && depth < DEEPEST {
                open.push((e.path(), path + "/", depth + 1));
            } else if kind.is_file() {
                entries.push(Entry { path, size: e.metadata().map_or(0, |m| m.len()), place: Place::File(e.path()) });
            }
        }
        if entries.len() > MOST { return Err(bad("In diesem Ordner liegen zu viele Dateien. Wähle den Ordner des Spiels selbst.")); }
    }
    Ok(Archive { entries, file: None, layout: (SECTOR, 0) })
}

impl Archive {
    fn at(&mut self, pos: u64, n: usize) -> io::Result<Vec<u8>> {
        let f = self.file.as_mut().ok_or_else(|| bad("keine Datei"))?;
        f.seek(SeekFrom::Start(pos))?;
        let mut d = vec![0; n];
        f.read_exact(&mut d).map_err(|e| if e.kind() == io::ErrorKind::UnexpectedEof { bad("Die Datei ist beschädigt oder unvollständig.") } else { e })?;
        Ok(d)
    }

    fn sectors(&mut self, first: u32, n: usize) -> io::Result<Vec<u8>> {
        let (step, skip) = self.layout;
        let d = self.at(first as u64 * step as u64, n * step)?;
        if step == SECTOR { return Ok(d); }
        Ok(d.chunks_exact(step).flat_map(|s| &s[skip..skip + SECTOR]).copied().collect())
    }

    /// Ein Verzeichnis oder etwas ähnlich Kleines.
    fn small(&mut self, first: u32, size: u64) -> io::Result<Vec<u8>> {
        if size > 4 << 20 { return Err(bad("Das Abbild ist beschädigt.")); }
        let mut d = self.sectors(first, (size as usize).div_ceil(SECTOR))?;
        d.truncate(size as usize);
        Ok(d)
    }

    fn add(&mut self, path: String, size: u64, place: Place) -> io::Result<()> {
        if self.entries.len() >= MOST { return Err(bad("Das Abbild ist beschädigt.")); }
        self.entries.push(Entry { path, size, place });
        Ok(())
    }

    fn iso(&mut self, volume: &[u8]) -> io::Result<()> {
        let mut open = vec![(u32_at(volume, 158)?, u32_at(volume, 166)?, String::new(), 0)];
        while let Some((at, size, before, depth)) = open.pop() {
            let d = self.small(at, size as u64)?;
            let mut i = 0;
            let mut pieces = vec![];
            while i < d.len() {
                let n = d[i] as usize;
                if n == 0 { i = (i / SECTOR + 1) * SECTOR; continue; } // Einträge gehen nicht über Sektorgrenzen
                let e = part(&d, i, n)?;
                i += n;
                let (at, size, flags) = (u32_at(e, 2)?, u32_at(e, 10)?, bytes::<1>(e, 25)?[0]);
                let name = part(e, 33, bytes::<1>(e, 32)?[0] as usize)?;
                if matches!(name, [0] | [1]) { continue; }
                let name = String::from_utf8_lossy(name);
                let path = format!("{before}{}", name.split(';').next().unwrap_or("").trim_end_matches('.'));
                if flags & 2 != 0 {
                    if depth < DEEPEST { open.push((at, size, path + "/", depth + 1)); }
                    continue;
                }
                pieces.push((at, size as u64));
                if flags & 0x80 != 0 { continue; } // die Datei geht im nächsten Eintrag weiter
                let pieces = std::mem::take(&mut pieces);
                self.add(path, pieces.iter().map(|p| p.1).sum(), Place::Sectors(pieces))?;
            }
        }
        Ok(())
    }

    /// Nur, was Brennprogramme für einfache CDs schreiben: eine Partition ohne Umwege.
    fn udf(&mut self) -> io::Result<()> {
        let anchor = self.sectors(256, 1)?;
        if u16_at(&anchor, 0)? != 2 { return Err(bad("kein UDF")); }
        let (size, first) = (u32_at(&anchor, 16)?, u32_at(&anchor, 20)?);
        let (mut start, mut set) = (None, None);
        for i in 0..(size as usize / SECTOR).min(64) as u32 {
            let d = self.sectors(first + i, 1)?;
            match u16_at(&d, 0)? {
                5 => start = Some(u32_at(&d, 188)?),
                6 => set = Some(u32_at(&d, 252)?),
                8 => break,
                _ => {}
            }
        }
        let (Some(start), Some(set)) = (start, set) else { return Err(bad("kein UDF")) };
        let place = |block: u32| start.checked_add(block).ok_or_else(|| bad("Das Abbild ist beschädigt."));
        let d = self.sectors(place(set)?, 1)?;
        let mut open = vec![(u32_at(&d, 404)?, String::new(), 0)];
        while let Some((node, before, depth)) = open.pop() {
            let (_, at) = self.node(start, node)?;
            let d = match at {
                Place::Bytes(b) => b,
                Place::Sectors(p) => {
                    let mut all = vec![];
                    for (at, n) in p { all.extend(self.small(at, n)?); }
                    all
                }
                _ => continue,
            };
            let mut i = 0;
            while i + 38 <= d.len() {
                if u16_at(&d, i)? != 257 { return Err(bad("Das Abbild ist beschädigt.")); }
                let (flags, len, node, more) = (d[i + 18], d[i + 19] as usize, u32_at(&d, i + 24)?, u16_at(&d, i + 36)? as usize);
                let name = part(&d, i + 38 + more, len)?;
                i += (38 + more + len + 3) & !3;
                if flags & 0xc != 0 || name.is_empty() { continue; } // gelöscht oder der Ordner darüber
                let name = if name[0] == 16 {
                    String::from_utf16_lossy(&name[1..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>())
                } else {
                    name[1..].iter().map(|&b| b as char).collect()
                };
                let path = format!("{before}{name}");
                if flags & 2 != 0 {
                    if depth < DEEPEST { open.push((node, path + "/", depth + 1)); }
                } else {
                    let (size, at) = self.node(start, node)?;
                    self.add(path, size, at)?;
                }
            }
        }
        Ok(())
    }

    /// Größe und Platz einer UDF-Datei.
    fn node(&mut self, start: u32, block: u32) -> io::Result<(u64, Place)> {
        let broken = || bad("Das Abbild ist beschädigt.");
        let d = self.sectors(start.checked_add(block).ok_or_else(broken)?, 1)?;
        let base = match u16_at(&d, 0)? { 261 => 176, 266 => 216, _ => return Err(broken()) };
        let size = u64::from_le_bytes(bytes(&d, 56)?);
        let (skip, n) = (u32_at(&d, base - 8)? as usize, u32_at(&d, base - 4)? as usize);
        let list = part(&d, base.checked_add(skip).ok_or_else(broken)?, n)?;
        let step = match u16_at(&d, 34)? & 7 { 0 => 8, 1 => 16, 3 => return Ok((size, Place::Bytes(list.to_vec()))), _ => return Err(broken()) };
        let mut left = size;
        let mut pieces = vec![];
        for e in list.chunks_exact(step) {
            let n = ((u32_at(e, 0)? & 0x3fff_ffff) as u64).min(left);
            if n == 0 { break; }
            pieces.push((start.checked_add(u32_at(e, 4)?).ok_or_else(broken)?, n));
            left -= n;
        }
        if left > 0 { return Err(broken()); }
        Ok((size, Place::Sectors(pieces)))
    }

    fn zip(&mut self) -> io::Result<()> {
        let size = self.file.as_ref().map_or(Ok(0), |f| f.metadata().map(|m| m.len()))?;
        // das Verzeichnis steht am Ende, dahinter nur noch ein Kommentar
        let tail = size.min(66_000);
        let d = self.at(size - tail, tail as usize)?;
        let end = d.windows(4).rposition(|w| w == b"PK\x05\x06").ok_or_else(|| bad("Die ZIP-Datei ist beschädigt oder unvollständig."))?;
        let (n, at) = (u32_at(&d, end + 12)?, u32_at(&d, end + 16)?);
        if at == u32::MAX { return Err(bad("ZIP-Dateien über 4 GB werden nicht unterstützt.")); }
        if n > 16 << 20 { return Err(bad("Die ZIP-Datei enthält zu viele Dateien.")); }
        let d = self.at(at as u64, n as usize)?;
        let mut i = 0;
        while i + 46 <= d.len() && d[i..i + 4] == *b"PK\x01\x02" {
            let (flags, how, crc) = (u16_at(&d, i + 8)?, u16_at(&d, i + 10)?, u32_at(&d, i + 16)?);
            let (packed, size, head) = (u32_at(&d, i + 20)?, u32_at(&d, i + 24)?, u32_at(&d, i + 42)?);
            let (a, b, c) = (u16_at(&d, i + 28)? as usize, u16_at(&d, i + 30)? as usize, u16_at(&d, i + 32)? as usize);
            let path = String::from_utf8_lossy(part(&d, i + 46, a)?).replace('\\', "/");
            i += 46 + a + b + c;
            if path.ends_with('/') { continue; }
            if flags & 1 != 0 { return Err(bad("Die ZIP-Datei ist mit einem Passwort geschützt.")); }
            self.add(path, size as u64, Place::Packed(head as u64, packed as u64, how, crc))?;
        }
        Ok(())
    }

    /// Schreibt den Inhalt einer Datei nach `out`.
    pub fn copy(&mut self, i: usize, out: &mut dyn Write) -> io::Result<()> {
        let size = self.entries[i].size;
        // für die Dauer herausgenommen, damit gleichzeitig gelesen werden kann
        let place = std::mem::replace(&mut self.entries[i].place, Place::Bytes(vec![]));
        let r = self.copy_from(&place, size, out);
        self.entries[i].place = place;
        r
    }

    fn copy_from(&mut self, place: &Place, size: u64, out: &mut dyn Write) -> io::Result<()> {
        let done = match place {
            Place::File(p) => io::copy(&mut File::open(p)?, out)?,
            Place::Bytes(b) => { out.write_all(b)?; b.len() as u64 }
            Place::Sectors(pieces) => {
                for &(mut at, mut left) in pieces {
                    while left > 0 {
                        let n = left.min(128 * SECTOR as u64) as usize;
                        let d = self.sectors(at, n.div_ceil(SECTOR))?;
                        out.write_all(&d[..n])?;
                        at += 128;
                        left -= n as u64;
                    }
                }
                size
            }
            &Place::Packed(head, packed, how, crc) => {
                let h = self.at(head, 30)?;
                let f = self.file.as_mut().ok_or_else(|| bad("keine Datei"))?;
                f.seek(SeekFrom::Start(head + 30 + u16_at(&h, 26)? as u64 + u16_at(&h, 28)? as u64))?;
                let data = io::BufReader::with_capacity(1 << 18, f.take(packed));
                let data: Box<dyn Read> = match how {
                    0 => Box::new(data),
                    8 => Box::new(flate2::bufread::DeflateDecoder::new(data)),
                    _ => return Err(bad("Die ZIP-Datei benutzt ein Packverfahren, das nicht unterstützt wird.")),
                };
                // nie mehr als angegeben
                let mut data = flate2::CrcReader::new(data.take(size));
                let n = io::copy(&mut data, out)?;
                if n == size && data.crc().sum() != crc { return Err(bad("Die ZIP-Datei ist beschädigt.")); }
                n
            }
        };
        if done == size { Ok(()) } else { Err(bad("Die Datei ist beschädigt oder unvollständig.")) }
    }
}
