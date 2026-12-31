#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
// Offline single-user Windows installer. The payload is data from pack.py.
use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;
use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

#[allow(dead_code)]
#[path = "../daftar.rs"]
mod daftar;

const TITLE: &str = concat!("Petualangan Si Jenius ", env!("CARGO_PKG_VERSION"));
const PAYLOAD: &[u8] = include_bytes!(env!("PSJ_PACK"));

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Berkas pemasang rusak. Unduh kembali versi lengkap.",
    )
}
fn number<const N: usize>(input: &mut &[u8]) -> io::Result<[u8; N]> {
    let mut b = [0; N];
    input.read_exact(&mut b)?;
    Ok(b)
}
fn next<'a>(data: &mut &'a [u8], n: usize) -> io::Result<&'a [u8]> {
    let (part, tail) = data.split_at_checked(n).ok_or_else(invalid)?;
    *data = tail;
    Ok(part)
}
fn safe_item(name: &str) -> bool {
    name.split('/').all(|s| {
        let stem = s
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_end()
            .to_ascii_uppercase();
        !s.is_empty()
            && !s.starts_with('.')
            && !s.ends_with([' ', '.'])
            && !s
                .chars()
                .any(|c| c.is_control() || r#"\:*?"<>|"#.contains(c))
            && !matches!(
                stem.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONOUT$" | "CONIN$"
            )
            && !(stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.as_bytes()[3].is_ascii_digit())
    })
}

// Claim a new directory atomically. A previous installation, an in-progress
// installation and a teacher's edited question files are always left alone.
fn fresh(parent: &Path, name: &str) -> io::Result<PathBuf> {
    for i in 1..=10000 {
        let folder = parent.join(if i == 1 {
            name.to_owned()
        } else {
            format!("{name} ({i})")
        });
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Folder versi baru tidak tersedia.",
    ))
}
fn unpack(mut input: &[u8], parent: &Path, label: &str) -> io::Result<PathBuf> {
    if next(&mut input, 8)? != b"PSJ5PK01" {
        return Err(invalid());
    }
    let count = u32::from_le_bytes(number(&mut input)?);
    if !(1..=65535).contains(&count) {
        return Err(invalid());
    }
    let folder = fresh(parent, label)?;
    let game = fill(input, count, &folder);
    if game.is_err() {
        // Half a game helps nobody. The folder is new, so all of it is ours.
        let _ = fs::remove_dir_all(&folder);
    }
    game
}
fn fill(mut input: &[u8], count: u32, folder: &Path) -> io::Result<PathBuf> {
    let mut game = None;
    for index in 0..count {
        let length = u16::from_le_bytes(number(&mut input)?) as usize;
        let raw = u32::from_le_bytes(number(&mut input)?) as usize;
        let size = u32::from_le_bytes(number(&mut input)?) as usize;
        let name = std::str::from_utf8(next(&mut input, length)?).map_err(|_| invalid())?;
        if !safe_item(name) || raw > 512 * 1024 * 1024 {
            return Err(invalid());
        }
        let dest = folder.join(name);
        if index == 0 {
            if name.contains('/') || !name.to_ascii_lowercase().ends_with(".exe") {
                return Err(invalid());
            }
            game = Some(dest.clone())
        }
        let bytes = decompress_to_vec_zlib_with_limit(next(&mut input, size)?, raw.max(1))
            .map_err(|_| invalid())?;
        if bytes.len() != raw {
            return Err(invalid());
        }
        fs::create_dir_all(dest.parent().ok_or_else(invalid)?)?;
        let mut file = File::create_new(&dest)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
    }
    if !input.is_empty() {
        return Err(invalid());
    }
    game.ok_or_else(invalid)
}

mod win {
    use super::{daftar::w, *};
    use std::{
        ffi::{c_void, OsString},
        os::windows::ffi::OsStringExt,
        ptr::null_mut,
    };
    type Object = *mut c_void;
    type Wide = *const u16;
    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHGetFolderPathW(
            owner: Object,
            folder: i32,
            token: Object,
            flags: u32,
            out: *mut u16,
        ) -> i32;
    }
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(reserved: Object, mode: u32) -> i32;
        fn CoUninitialize();
        fn CoCreateInstance(
            class: *const Guid,
            outer: Object,
            context: u32,
            iid: *const Guid,
            out: *mut Object,
        ) -> i32;
    }
    fn check(hr: i32) -> io::Result<()> {
        if hr < 0 {
            Err(io::Error::other(format!("Windows {hr:#010x}")))
        } else {
            Ok(())
        }
    }
    pub fn folder(kind: i32) -> io::Result<PathBuf> {
        let mut buf = [0; 260];
        check(unsafe { SHGetFolderPathW(null_mut(), kind, null_mut(), 0, buf.as_mut_ptr()) })?;
        let n = buf.iter().position(|&c| c == 0).ok_or_else(invalid)?;
        if n == 0 {
            return Err(invalid());
        }
        Ok(PathBuf::from(OsString::from_wide(&buf[..n])))
    }
    // Windows Shell Link COM interfaces. Unused slots preserve the ABI layout.
    #[repr(C)]
    struct Unknown {
        query: unsafe extern "system" fn(Object, *const Guid, *mut Object) -> i32,
        add_ref: usize,
        release: unsafe extern "system" fn(Object) -> u32,
    }
    #[repr(C)]
    struct ShellLinkW {
        base: Unknown,
        skip_get_path_to_get_workdir: [usize; 6],
        set_workdir: unsafe extern "system" fn(Object, Wide) -> i32,
        skip_get_arguments_to_resolve: [usize; 10],
        set_path: unsafe extern "system" fn(Object, Wide) -> i32,
    }
    #[repr(C)]
    struct PersistFile {
        base: Unknown,
        skip_class_id_dirty_load: [usize; 3],
        save: unsafe extern "system" fn(Object, Wide, i32) -> i32,
    }
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() }
        }
    }
    struct Interface(Object);
    impl Drop for Interface {
        fn drop(&mut self) {
            unsafe {
                let vt = &**self.0.cast::<*const Unknown>();
                (vt.release)(self.0);
            }
        }
    }
    fn create_link(exe: &Path, out: &Path) -> io::Result<()> {
        let tail = [0xc0, 0, 0, 0, 0, 0, 0, 0x46];
        let clsid = Guid(0x00021401, 0, 0, tail);
        let iid_link = Guid(0x000214f9, 0, 0, tail);
        let iid_file = Guid(0x0000010b, 0, 0, tail);
        let dir = exe.parent().ok_or_else(invalid)?;
        // Each COM pointer belongs to this STA and is released before uninitializing.
        unsafe {
            check(CoInitializeEx(null_mut(), 2))?;
            let _apartment = Apartment;
            let mut obj = null_mut();
            check(CoCreateInstance(&clsid, null_mut(), 1, &iid_link, &mut obj))?;
            let _link = Interface(obj);
            let vt = &**obj.cast::<*const ShellLinkW>();
            check((vt.set_path)(obj, w(exe).as_ptr()))?;
            check((vt.set_workdir)(obj, w(dir).as_ptr()))?;
            let mut persist = null_mut();
            check((vt.base.query)(obj, &iid_file, &mut persist))?;
            let _file = Interface(persist);
            let pvt = &**persist.cast::<*const PersistFile>();
            check((pvt.save)(persist, w(out).as_ptr(), 1))
        }
    }
    pub fn shortcut(game: &Path) -> io::Result<PathBuf> {
        let programs = folder(2)?;
        let dir = game.parent().ok_or_else(invalid)?;
        let name = dir.file_name().ok_or_else(invalid)?.to_string_lossy();
        let file = dir.join(format!("{name}.lnk"));
        if file.try_exists()? {
            return Err(invalid());
        }
        create_link(game, &file)?;
        let bytes = fs::read(&file)?;
        // Someone threw this folder away by hand once. Its old shortcut is used again.
        let ours: Vec<u8> = dir
            .to_string_lossy()
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let old =
            |p: &Path| fs::read(p).is_ok_and(|b| b.windows(ours.len()).any(|part| part == ours));
        for i in 1..=10000 {
            let dst = programs.join(if i == 1 {
                format!("{name}.lnk")
            } else {
                format!("{name} ({i}).lnk")
            });
            let open = if old(&dst) {
                File::create(&dst)
            } else {
                File::create_new(&dst)
            };
            match open {
                Ok(mut f) => {
                    f.write_all(&bytes)?;
                    f.sync_all()?;
                    return Ok(dst);
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::other("Nama pintasan sudah digunakan."))
    }
}

fn install() -> io::Result<()> {
    let programs = win::folder(0x1c)?.join("Programs");
    let prompt=format!("Pasang {TITLE} untuk akun Windows ini?\n\nLokasi awal\n{}\n\nPemasang akan membuat pintasan di menu Mulai. Jika folder sudah ada, salinan baru mendapat nomor. Game lama dan bank soal lama tetap utuh.",programs.join(TITLE).display());
    if !daftar::ask(TITLE, &prompt, 0x124) {
        return Ok(());
    }
    fs::create_dir_all(&programs)?;
    let game = unpack(PAYLOAD, &programs, TITLE)?;
    let link = win::shortcut(&game);
    daftar::add(&game, link.as_deref().ok())?;
    let link = match link {
        Ok(location) => format!(
            "Cari {} di menu Mulai.",
            location.file_stem().unwrap_or_default().to_string_lossy()
        ),
        Err(_) => {
            "Pintasan belum dibuat. Buka berkas game langsung dari lokasi di atas.".to_string()
        }
    };
    let msg = format!(
        "Pemasangan selesai.\n\n{}\n\n{link}\n\nBuka game sekarang?",
        game.display()
    );
    if daftar::ask(TITLE, &msg, 0x44) {
        Command::new(&game)
            .current_dir(game.parent().ok_or_else(invalid)?)
            .spawn()?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    if let Some(arg) = args.next() {
        if arg != "--uji-lokal" || args.next().is_some() {
            return ExitCode::from(2);
        }
        let result = env::current_dir().and_then(|cwd| unpack(PAYLOAD, &cwd, "Uji-PSJ"));
        return match result {
            Ok(_) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    match install() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            daftar::ask(
                TITLE,
                &format!("Ada kendala saat memasang atau membuka game.\n\n{e}"),
                0x10,
            );
            ExitCode::FAILURE
        }
    }
}
