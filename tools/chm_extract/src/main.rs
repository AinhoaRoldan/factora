//! Extrae todos los ficheros de un .chm a un directorio.
use chmlib::{ChmFile, Filter};
use std::{env, fs, path::PathBuf};

fn main() {
    let args: Vec<String> = env::args().collect();
    let (src, out) = (&args[1], PathBuf::from(&args[2]));
    let mut chm = ChmFile::open(src).expect("no se pudo abrir el CHM");
    let mut entries = Vec::new();
    chm.for_each(Filter::NORMAL | Filter::FILES, |_, unit| {
        entries.push(unit.path().unwrap().to_path_buf());
        chmlib::Continuation::Continue
    })
    .unwrap();
    for p in entries {
        let unit = chm.find(&p).unwrap();
        let mut buf = vec![0u8; unit.length() as usize];
        chm.read(&unit, 0, &mut buf).unwrap();
        let dest = out.join(p.strip_prefix("/").unwrap_or(&p));
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::write(dest, buf).unwrap();
    }
}
