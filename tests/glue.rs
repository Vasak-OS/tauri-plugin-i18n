//! Pruebas del pegamento del plugin contra el runtime simulado de Tauri: el
//! `setup` de `init_with_data` y `PluginI18n::new_with_data`, sin webview.

use tauri::{
    test::{mock_builder, mock_context, noop_assets, MockRuntime},
    App, Manager,
};
use tauri_plugin_i18n_vsk::{init_with_data, PluginI18n};

fn app_con(
    locale: Option<&str>,
    bundled: Vec<(&str, &str, &str)>,
    path: Option<String>,
) -> App<MockRuntime> {
    let bundled = bundled
        .into_iter()
        .map(|(l, e, c)| (l.to_string(), e.to_string(), c.to_string()))
        .collect();
    mock_builder()
        .plugin(init_with_data(locale.map(String::from), bundled, path))
        .build(mock_context(noop_assets()))
        .expect("el app de prueba arranca con el plugin")
}

const ES: &str = "inicio:\n  titulo: Hola\n";

#[test]
fn el_setup_registra_el_estado_con_los_catalogos_embebidos() {
    let app = app_con(Some("es"), vec![("es", "yml", ES)], None);
    let i18n = app.state::<PluginI18n<MockRuntime>>();
    assert_eq!(i18n.get_locale(), "es");
    assert_eq!(i18n.translate("inicio.titulo"), Some("Hola"));
}

#[test]
fn sin_idioma_el_setup_usa_en_por_omision() {
    let app = app_con(
        None,
        vec![("en", "yml", "inicio:\n  titulo: Hello\n")],
        None,
    );
    let i18n = app.state::<PluginI18n<MockRuntime>>();
    assert_eq!(i18n.get_locale(), "en");
    assert_eq!(i18n.translate("inicio.titulo"), Some("Hello"));
}

/// Directorio temporal que se borra por `Drop`, incluso si la prueba paniquea.
struct DirTemporal(std::path::PathBuf);

impl DirTemporal {
    fn nuevo(quien: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("i18n-glue-{}-{quien}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for DirTemporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn el_setup_respeta_la_ruta_de_catalogos_y_le_gana_a_lo_embebido() {
    let dir = DirTemporal::nuevo("ruta");
    std::fs::write(dir.0.join("es.yml"), "inicio:\n  titulo: DESDE-DISCO\n").unwrap();

    let app = app_con(
        Some("es"),
        vec![("es", "yml", ES)],
        Some(dir.0.to_string_lossy().to_string()),
    );
    let i18n = app.state::<PluginI18n<MockRuntime>>();
    assert_eq!(i18n.translate("inicio.titulo"), Some("DESDE-DISCO"));
}

#[test]
fn sin_ruta_el_setup_traduce_con_lo_embebido() {
    // Valor inconfundible: si sale exactamente éste, la fuente es lo embebido y
    // no un catálogo en disco que el descubrimiento haya encontrado.
    let app = app_con(
        Some("es"),
        vec![("es", "yml", "inicio:\n  titulo: HOLA-EMBEBIDO-7F3A\n")],
        None,
    );
    let i18n = app.state::<PluginI18n<MockRuntime>>();
    assert_eq!(i18n.translate("inicio.titulo"), Some("HOLA-EMBEBIDO-7F3A"));
}

#[test]
fn new_with_data_expone_idiomas_traduccion_y_cambio_de_idioma() {
    let app = mock_builder()
        .build(mock_context(noop_assets()))
        .expect("app de prueba");
    let i18n = PluginI18n::new_with_data(
        app.handle().clone(),
        "es".into(),
        None,
        &[
            ("es", "yml", ES),
            ("en", "yml", "inicio:\n  titulo: Hello\n"),
        ],
    );

    assert_eq!(i18n.available_locales(), vec!["en", "es"]);
    assert_eq!(i18n.translate("inicio.titulo"), Some("Hola"));
    assert_eq!(i18n.translate("no.existe"), None);

    i18n.set_locale("en");
    assert_eq!(i18n.get_locale(), "en");
    assert_eq!(i18n.translate("inicio.titulo"), Some("Hello"));

    let datos = i18n.get_translations_data();
    assert_eq!(datos.len(), 2);

    // Un idioma sin catálogo no traduce nada en lugar de fallar.
    i18n.set_locale("fr");
    assert_eq!(i18n.translate("inicio.titulo"), None);
}
