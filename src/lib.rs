use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

pub use models::*;

mod backend;
mod commands;
mod discovery;
mod error;
mod models;

pub use error::{Error, Result};

/// Initializes the plugin.
///
/// # Arguments
///
/// * `locale` - Optional default locale (e.g., "en", "es"). Defaults to "en".
/// * `locales_path` - Optional path to locales directory. If None, uses "src-tauri/locales" or "../locales".
pub fn init<R: Runtime>(locale: Option<String>) -> TauriPlugin<R> {
    init_with_path(locale, None)
}

/// Initializes the plugin with a custom locales path.
pub fn init_with_path<R: Runtime>(
    locale: Option<String>,
    locales_path: Option<String>,
) -> TauriPlugin<R> {
    init_with_data(locale, Vec::new(), locales_path)
}

/// Inicializa el plugin con catálogos que la aplicación embebió en su binario.
///
/// Cada entrada es `(idioma, extensión, contenido)` —por ejemplo
/// `("es".to_string(), "yml".to_string(), include_str!("../locales/es.yml").to_string())`—.
/// Es la forma de traducir
/// donde no hay un directorio de catálogos en disco: en Android y en iOS no
/// existe ni la ruta relativa al ejecutable ni `/usr/share/<paquete>/locales`,
/// así que sin datos embebidos la interfaz sale en claves crudas.
///
/// `locales_path` se sigue respetando como override de ejecución: si existe,
/// sus claves le ganan a las embebidas, para poder cambiar una traducción sin
/// recompilar en escritorio.
///
/// # Arguments
///
/// * `locale` - Optional default locale (e.g., "en", "es"). Defaults to "en".
/// * `bundled` - Catálogos embebidos: `(locale, extension, content)`.
/// * `locales_path` - Optional runtime locales directory that overrides the bundled data.
pub fn init_with_data<R: Runtime>(
    locale: Option<String>,
    bundled: Vec<(String, String, String)>,
    locales_path: Option<String>,
) -> TauriPlugin<R> {
    Builder::new("i18n")
        .invoke_handler(tauri::generate_handler![
            commands::load_translations,
            commands::translate,
            commands::set_locale,
            commands::get_locale,
            commands::get_available_locales,
        ])
        .setup(move |app, _api| {
            let default_locale = locale.clone().unwrap_or("en".to_string());

            // Dónde están los catálogos. Ver `discovery`: es la parte que se
            // rompe callado, porque sin ella la aplicación abre igual y muestra
            // las claves crudas en lugar de los textos.
            let found_locales_path = locales_path.clone().or_else(|| {
                let exe = std::env::current_exe().ok();
                let cwd = std::env::current_dir().ok();
                let candidatas = discovery::candidate_paths(exe.as_deref(), cwd.as_deref());

                match discovery::first_existing(&candidatas) {
                    Some(ruta) => Some(ruta.to_string_lossy().to_string()),
                    None => {
                        // Se avisa sólo cuando no se encontró, que es el caso en
                        // que hace falta: los textos van a salir como claves y sin
                        // esto no hay ninguna pista de por qué.
                        eprintln!(
                            "[i18n] no se encontró el directorio de catálogos; se usan los \
                             empaquetados. Se buscó en: {}",
                            candidatas
                                .iter()
                                .map(|r| r.display().to_string())
                                .collect::<Vec<_>>()
                                .join(", ")
                        );
                        None
                    }
                }
            });

            // `Vec<(String, String, String)>` -> `&[(&str, &str, &str)]`, que es
            // lo que espera el backend. Los contenidos vienen de `include_str!`,
            // así que no hay copia de los textos, sólo de los punteros.
            let app_bundled: Vec<(&str, &str, &str)> = bundled
                .iter()
                .map(|(locale, ext, content)| (locale.as_str(), ext.as_str(), content.as_str()))
                .collect();

            app.manage(PluginI18n::new_with_data(
                app.clone(),
                default_locale,
                found_locales_path,
                &app_bundled,
            ));

            Ok(())
        })
        .build()
}
