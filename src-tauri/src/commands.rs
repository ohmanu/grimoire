use std::ops::{Deref, DerefMut};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;
use serde::Serialize;
use tauri::State;

use crate::covers;
use crate::error::{AppError, AppResult};
use crate::models::{Book, BookInput, Dictionary, NamedCount};
use crate::transfer::{self, ExportFormat, ImportReport};
use crate::{repo, search};

pub struct Db {
    /// None si la base de datos no se pudo abrir al arrancar (la app se abre
    /// igualmente y explica el motivo, en vez de cerrarse sin más) o si ya se
    /// cerró al salir.
    conn: Mutex<Option<Connection>>,
    startup_error: Option<String>,
    pub data_dir: PathBuf,
}

/// Acceso exclusivo a la conexión abierta; `Db::lock` garantiza que existe.
pub struct ConnGuard<'a>(MutexGuard<'a, Option<Connection>>);

impl Deref for ConnGuard<'_> {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        self.0.as_ref().expect("Db::lock comprueba que la conexión existe")
    }
}

impl DerefMut for ConnGuard<'_> {
    fn deref_mut(&mut self) -> &mut Connection {
        self.0.as_mut().expect("Db::lock comprueba que la conexión existe")
    }
}

impl Db {
    pub fn new(conn: Connection, data_dir: PathBuf) -> Self {
        Self { conn: Mutex::new(Some(conn)), startup_error: None, data_dir }
    }

    pub fn failed(error: String, data_dir: PathBuf) -> Self {
        Self { conn: Mutex::new(None), startup_error: Some(error), data_dir }
    }

    /// Si un comando anterior falló con pánico, la conexión sigue siendo
    /// válida (las transacciones sin commit se deshacen solas), así que se
    /// recupera en lugar de dejar la app inservible.
    fn guard(&self) -> MutexGuard<'_, Option<Connection>> {
        self.conn.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn lock(&self) -> AppResult<ConnGuard<'_>> {
        let guard = self.guard();
        if guard.is_some() {
            return Ok(ConnGuard(guard));
        }
        Err(AppError::Unavailable(
            self.startup_error.clone().unwrap_or_else(|| "La biblioteca ya está cerrada.".into()),
        ))
    }

    /// Cierra la base de datos al salir. Al cerrarse la última conexión,
    /// SQLite vuelca el WAL en `grimoire.db` y borra `-wal` y `-shm`: la
    /// carpeta queda con un único archivo, lista para copiarse a otro equipo.
    pub fn close(&self) {
        if let Some(conn) = self.guard().take() {
            if let Err((_, err)) = conn.close() {
                eprintln!("No se pudo cerrar la biblioteca: {err}");
            }
        }
    }

    pub fn covers_dir(&self) -> PathBuf {
        self.data_dir.join(covers::COVERS_DIR)
    }

    fn delete_covers(&self, names: &[String]) {
        for name in names {
            covers::delete_file(&self.covers_dir(), name);
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    version: &'static str,
    data_dir: String,
    covers_dir: String,
    startup_error: Option<String>,
}

// Los comandos son `async` para que Tauri los ejecute fuera del hilo de la
// ventana: una consulta lenta nunca congela la interfaz.

#[tauri::command]
pub async fn app_info(db: State<'_, Db>) -> AppResult<AppInfo> {
    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        data_dir: db.data_dir.display().to_string(),
        covers_dir: db.covers_dir().display().to_string(),
        startup_error: db.startup_error.clone(),
    })
}

#[tauri::command]
pub async fn list_books(db: State<'_, Db>) -> AppResult<Vec<Book>> {
    repo::list_books(&*db.lock()?)
}

#[tauri::command]
pub async fn get_book(db: State<'_, Db>, id: i64) -> AppResult<Book> {
    repo::get_book(&*db.lock()?, id)
}

#[tauri::command]
pub async fn create_book(db: State<'_, Db>, input: BookInput) -> AppResult<Book> {
    repo::create_book(&mut *db.lock()?, input)
}

#[tauri::command]
pub async fn update_book(db: State<'_, Db>, id: i64, input: BookInput) -> AppResult<Book> {
    repo::update_book(&mut *db.lock()?, id, input)
}

#[tauri::command]
pub async fn trash_book(db: State<'_, Db>, id: i64) -> AppResult<()> {
    repo::trash_book(&*db.lock()?, id)
}

#[tauri::command]
pub async fn restore_book(db: State<'_, Db>, id: i64) -> AppResult<Book> {
    repo::restore_book(&*db.lock()?, id)
}

#[tauri::command]
pub async fn list_trash(db: State<'_, Db>) -> AppResult<Vec<Book>> {
    repo::list_trash(&*db.lock()?)
}

#[tauri::command]
pub async fn purge_book(db: State<'_, Db>, id: i64) -> AppResult<()> {
    let covers = repo::purge_book(&mut *db.lock()?, id)?;
    db.delete_covers(&covers);
    Ok(())
}

#[tauri::command]
pub async fn empty_trash(db: State<'_, Db>) -> AppResult<usize> {
    let (removed, covers) = repo::empty_trash(&mut *db.lock()?)?;
    db.delete_covers(&covers);
    Ok(removed)
}

#[tauri::command]
pub async fn search_books(db: State<'_, Db>, query: search::SearchQuery) -> AppResult<search::SearchResult> {
    search::search(&*db.lock()?, &query)
}

#[tauri::command]
pub async fn library_stats(db: State<'_, Db>) -> AppResult<search::Stats> {
    search::stats(&*db.lock()?)
}

#[tauri::command]
pub async fn distinct_values(db: State<'_, Db>, field: search::TextField) -> AppResult<Vec<String>> {
    search::distinct_values(&*db.lock()?, field)
}

#[tauri::command]
pub async fn set_cover(db: State<'_, Db>, id: i64, data: String) -> AppResult<Book> {
    covers::set_cover(&*db.lock()?, &db.covers_dir(), id, &data)
}

#[tauri::command]
pub async fn remove_cover(db: State<'_, Db>, id: i64) -> AppResult<Book> {
    covers::remove_cover(&*db.lock()?, &db.covers_dir(), id)
}

#[tauri::command]
pub async fn list_dictionary(db: State<'_, Db>, kind: Dictionary) -> AppResult<Vec<NamedCount>> {
    repo::list_dictionary(&*db.lock()?, kind)
}

#[tauri::command]
pub async fn rename_entry(db: State<'_, Db>, kind: Dictionary, id: i64, name: String) -> AppResult<i64> {
    repo::rename_entry(&mut *db.lock()?, kind, id, &name)
}

#[tauri::command]
pub async fn delete_entry(db: State<'_, Db>, kind: Dictionary, id: i64) -> AppResult<()> {
    repo::delete_entry(&*db.lock()?, kind, id)
}

/// `path` lo elige el usuario en el diálogo nativo de guardar.
#[tauri::command]
pub async fn export_books(db: State<'_, Db>, path: PathBuf, format: ExportFormat) -> AppResult<usize> {
    transfer::export_to(&*db.lock()?, &path, format)
}

/// `path` lo elige el usuario en el diálogo nativo de abrir.
#[tauri::command]
pub async fn import_books(db: State<'_, Db>, path: PathBuf) -> AppResult<ImportReport> {
    transfer::import_from(&mut *db.lock()?, &path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn close_leaves_only_the_database_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(db::DB_FILE);
        let state = Db::new(db::open(&path).unwrap(), dir.path().to_path_buf());
        repo::create_book(&mut state.lock().unwrap(), BookInput { title: "Uno".into(), ..Default::default() })
            .unwrap();
        let wal = dir.path().join(format!("{}-wal", db::DB_FILE));
        let shm = dir.path().join(format!("{}-shm", db::DB_FILE));
        assert!(wal.exists() && shm.exists(), "WAL activo mientras está abierta");

        state.close();
        assert!(!wal.exists(), "queda {wal:?}");
        assert!(!shm.exists(), "queda {shm:?}");
        assert!(matches!(state.lock(), Err(AppError::Unavailable(_))));
        state.close(); // cerrar dos veces no falla

        // Lo escrito sigue ahí al volver a abrir.
        let reopened = db::open(&path).unwrap();
        assert_eq!(repo::list_books(&reopened).unwrap().len(), 1);
    }
}
