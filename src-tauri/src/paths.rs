use std::fs;
use std::path::{Path, PathBuf};

/// Carpeta donde viven `grimoire.db` y las copias de seguridad.
///
/// 1. `GRIMOIRE_DATA_DIR`, si está definida.
/// 2. En desarrollo, `data/` en la raíz del proyecto (sobrevive a `cargo clean`).
/// 3. En macOS, la carpeta de datos del sistema
///    (`~/Library/Application Support/<identificador>/`): el ejecutable está
///    dentro de `Grimoire.app`, y guardar ahí los datos rompería la firma del
///    paquete y se perderían al reemplazar la app.
/// 4. La carpeta del ejecutable: la app es portable, se copia la carpeta y van
///    los datos con ella.
/// 5. Si esa carpeta no admite escritura (p. ej. Archivos de programa), la
///    carpeta de datos de usuario que da el sistema.
pub fn data_dir(system_dir: Option<PathBuf>) -> PathBuf {
    resolve(Inputs {
        env_dir: std::env::var_os("GRIMOIRE_DATA_DIR").map(PathBuf::from),
        debug: cfg!(debug_assertions),
        macos: cfg!(target_os = "macos"),
        beside_exe: || std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf)),
        system_dir,
        writable: is_writable,
    })
}

struct Inputs<E, W> {
    env_dir: Option<PathBuf>,
    debug: bool,
    macos: bool,
    /// Se calcula solo si hace falta.
    beside_exe: E,
    system_dir: Option<PathBuf>,
    writable: W,
}

fn resolve<E, W>(inputs: Inputs<E, W>) -> PathBuf
where
    E: FnOnce() -> Option<PathBuf>,
    W: Fn(&Path) -> bool,
{
    if let Some(dir) = inputs.env_dir {
        return dir;
    }
    if inputs.debug {
        return Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("data");
    }
    if inputs.macos {
        if let Some(dir) = inputs.system_dir {
            return dir;
        }
    }
    match ((inputs.beside_exe)(), inputs.system_dir) {
        (Some(dir), _) if (inputs.writable)(&dir) => dir,
        (_, Some(system_dir)) => system_dir,
        (Some(dir), None) => dir,
        (None, None) => PathBuf::from("."),
    }
}

fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(".grimoire-write-test");
    let ok = fs::write(&probe, b"").is_ok();
    let _ = fs::remove_file(&probe);
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE_DIR: &str = "/apps/Grimoire";
    const SYSTEM_DIR: &str = "/home/user/data/com.grimoire";

    /// Release, sin variable de entorno; el resto se ajusta en cada test.
    fn release(macos: bool, exe_writable: bool) -> PathBuf {
        resolve(Inputs {
            env_dir: None,
            debug: false,
            macos,
            beside_exe: || Some(PathBuf::from(EXE_DIR)),
            system_dir: Some(PathBuf::from(SYSTEM_DIR)),
            writable: move |_: &Path| exe_writable,
        })
    }

    #[test]
    fn detects_writable_dir() {
        let dir = tempfile::tempdir().unwrap();
        assert!(is_writable(dir.path()));
        assert!(!is_writable(&dir.path().join("no-existe")));
    }

    #[test]
    fn env_var_wins_everywhere() {
        for (debug, macos) in [(false, false), (false, true), (true, false), (true, true)] {
            let dir = resolve(Inputs {
                env_dir: Some(PathBuf::from("/custom")),
                debug,
                macos,
                beside_exe: || Some(PathBuf::from(EXE_DIR)),
                system_dir: Some(PathBuf::from(SYSTEM_DIR)),
                writable: |_: &Path| true,
            });
            assert_eq!(dir, PathBuf::from("/custom"));
        }
    }

    #[test]
    fn debug_uses_repo_data_dir_on_every_os() {
        for macos in [false, true] {
            let dir = resolve(Inputs {
                env_dir: None,
                debug: true,
                macos,
                beside_exe: || Some(PathBuf::from(EXE_DIR)),
                system_dir: Some(PathBuf::from(SYSTEM_DIR)),
                writable: |_: &Path| true,
            });
            assert!(dir.ends_with("../data"), "{dir:?}");
        }
    }

    #[test]
    fn portable_beside_exe_when_writable() {
        assert_eq!(release(false, true), PathBuf::from(EXE_DIR));
    }

    #[test]
    fn system_dir_when_exe_dir_not_writable() {
        assert_eq!(release(false, false), PathBuf::from(SYSTEM_DIR));
    }

    #[test]
    fn macos_release_never_uses_exe_dir() {
        assert_eq!(release(true, true), PathBuf::from(SYSTEM_DIR));
        assert_eq!(release(true, false), PathBuf::from(SYSTEM_DIR));
    }

    #[test]
    fn macos_does_not_look_up_exe_when_system_dir_known() {
        let dir = resolve(Inputs {
            env_dir: None,
            debug: false,
            macos: true,
            beside_exe: || panic!("no debería consultar el ejecutable"),
            system_dir: Some(PathBuf::from(SYSTEM_DIR)),
            writable: |_: &Path| true,
        });
        assert_eq!(dir, PathBuf::from(SYSTEM_DIR));
    }

    #[test]
    fn macos_without_system_dir_falls_back_to_portable_rules() {
        let dir = resolve(Inputs {
            env_dir: None,
            debug: false,
            macos: true,
            beside_exe: || Some(PathBuf::from(EXE_DIR)),
            system_dir: None,
            writable: |_: &Path| true,
        });
        assert_eq!(dir, PathBuf::from(EXE_DIR));
    }
}
