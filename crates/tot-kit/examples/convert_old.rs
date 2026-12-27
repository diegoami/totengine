//! `convert_old FOLDER OUT`: every save and scenario of an older edition under FOLDER, converted by `tot_kit::old_save`, as
//! OUT/<number>, with the list OUT/list of numbers and paths. For `tools/old_save_check.py`; the results stay private.
use std::path::{Path, PathBuf};

fn walk(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, found);
        } else {
            found.push(path);
        }
    }
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1).map(PathBuf::from);
    let (Some(folder), Some(out)) = (args.next(), args.next()) else {
        return Err("usage: convert_old FOLDER OUT".into());
    };
    let mut files = Vec::new();
    walk(&folder, &mut files);
    files.sort();
    let (mut list, mut n) = (String::new(), 0);
    for path in files {
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        if tot_kit::old_save::old_number(&bytes).is_none() {
            continue;
        }
        let new = match tot_kit::old_save::modern_save(&bytes) {
            Err(why @ tot_kit::SavError::OldEvents) => {
                eprintln!("{path:?}: {why}");
                continue;
            }
            new => new.map_err(|e| format!("{path:?}: {e}"))?,
        };
        std::fs::write(out.join(n.to_string()), &new).map_err(|e| e.to_string())?;
        let path = path.strip_prefix(&folder).map_err(|e| e.to_string())?;
        list += &format!("{n} {}\n", path.display());
        n += 1;
    }
    std::fs::write(out.join("list"), list).map_err(|e| e.to_string())
}
