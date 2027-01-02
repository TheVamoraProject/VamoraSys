use crate::config::SettingsPaths;
use rusqlite::{Connection, OpenFlags};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use thiserror::Error;

pub const VAMIFY_DATABASE: &str = "vamify.db";
pub const SETTINGS_DATABASE: &str = "settings.db";
pub const CORE_DATABASES: [&str; 2] = [VAMIFY_DATABASE, SETTINGS_DATABASE];
/// vamify.db holds customization only: how the system looks.
pub const VAMIFY_TABLES: [&str; 9] = [
    "appearance",
    "icons",
    "homescreen",
    "lockscreen",
    "wm",
    "statusbar",
    "dock",
    "startmenu",
    "notifications",
];
/// settings.db holds every other setting: how the system behaves.
pub const SETTINGS_TABLES: [&str; 11] = [
    "display",
    "keyboard",
    "bootloader",
    "accessibility",
    "sound",
    // first-boot setup choices
    "region",
    "updates",
    "ai",
    "screentime",
    "security",
    "privacy",
];
/// Retired database. Its rows are moved into settings.db and the file is removed.
pub const LEGACY_ACCESSIBILITY_DATABASE: &str = "accessibility.db";

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid setting: {0}")]
    InvalidSetting(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub table: String,
    pub key: String,
    pub value: String,
    pub value_type: String,
}

#[derive(Clone, Copy)]
struct DefaultSetting {
    table: &'static str,
    key: &'static str,
    value: &'static str,
    value_type: &'static str,
}

const ALL_DEFAULTS: [DefaultSetting; 81] = [
    DefaultSetting {
        table: "appearance",
        key: "cursor_theme",
        value: "breeze_cursors",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "theme",
        value: "light",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "accent_color",
        value: "#2563eb",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "osbanner",
        value: "0",
        value_type: "integer",
    },
    DefaultSetting {
        table: "appearance",
        key: "panel_style",
        value: "tint",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "primary_color",
        value: "#2563eb",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "secondary_color",
        value: "#0ea5e9",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "surface_color",
        value: "#eff6ff",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "text_color",
        value: "#0f172a",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "success_color",
        value: "#16a34a",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "warning_color",
        value: "#f59e0b",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "error_color",
        value: "#dc2626",
        value_type: "string",
    },
    DefaultSetting {
        table: "appearance",
        key: "font_size",
        value: "16",
        value_type: "integer",
    },
    DefaultSetting {
        table: "appearance",
        key: "icon_theme",
        value: "default",
        value_type: "string",
    },
    DefaultSetting {
        table: "display",
        key: "scale",
        value: "1.0",
        value_type: "real",
    },
    DefaultSetting {
        table: "icons",
        key: "corner_radius",
        value: "44",
        value_type: "integer",
    },
    DefaultSetting {
        table: "icons",
        key: "style",
        value: "normal",
        value_type: "string",
    },
    DefaultSetting {
        table: "icons",
        key: "bg_color",
        value: "#2563eb",
        value_type: "string",
    },
    DefaultSetting {
        table: "icons",
        key: "stroke",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "icons",
        key: "stroke_color",
        value: "#0f172a",
        value_type: "string",
    },
    DefaultSetting {
        table: "homescreen",
        key: "layout",
        value: "default",
        value_type: "string",
    },
    DefaultSetting {
        table: "homescreen",
        key: "grid",
        value: "13x6",
        value_type: "string",
    },
    DefaultSetting {
        table: "homescreen",
        key: "widgets",
        value: "clock",
        value_type: "string",
    },
    DefaultSetting {
        table: "homescreen",
        key: "wallpaper",
        value: "default",
        value_type: "string",
    },
    DefaultSetting {
        table: "homescreen",
        key: "icon_size",
        value: "48",
        value_type: "integer",
    },
    // idle time before locking (0 = never), then before the screen goes off
    DefaultSetting {
        table: "lockscreen",
        key: "clock_font",
        value: "default",
        value_type: "string",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "clock",
        value: "1",
        value_type: "integer",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "date",
        value: "1",
        value_type: "integer",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "date_format",
        value: "default",
        value_type: "string",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "shortcuts",
        value: "1",
        value_type: "integer",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "shortcut_left",
        value: "flashlight",
        value_type: "string",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "shortcut_right",
        value: "camera",
        value_type: "string",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "idle_seconds",
        value: "300",
        value_type: "integer",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "screen_off_seconds",
        value: "30",
        value_type: "integer",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "clock_style",
        value: "digital",
        value_type: "string",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "show_date",
        value: "true",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "show_notifications",
        value: "true",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "homescreen",
        key: "unlock_animation",
        value: "1",
        value_type: "integer",
    },
    DefaultSetting {
        table: "startmenu",
        key: "animation",
        value: "7",
        value_type: "integer",
    },
    DefaultSetting {
        table: "lockscreen",
        key: "wallpaper",
        value: "default",
        value_type: "string",
    },
    DefaultSetting {
        table: "wm",
        key: "animations",
        value: "true",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "wm",
        key: "transparency",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "wm",
        key: "window_effects",
        value: "true",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "wm",
        key: "focus_mode",
        value: "click",
        value_type: "string",
    },
    DefaultSetting {
        table: "notifications",
        key: "position",
        value: "top-right",
        value_type: "string",
    },
    DefaultSetting {
        table: "wm",
        key: "mode",
        value: "stacking",
        value_type: "string",
    },
    DefaultSetting {
        table: "wm",
        key: "corner_radius_top_left",
        value: "12",
        value_type: "integer",
    },
    DefaultSetting {
        table: "wm",
        key: "corner_radius_top_right",
        value: "12",
        value_type: "integer",
    },
    DefaultSetting {
        table: "wm",
        key: "corner_radius_bottom_left",
        value: "12",
        value_type: "integer",
    },
    DefaultSetting {
        table: "wm",
        key: "corner_radius_bottom_right",
        value: "12",
        value_type: "integer",
    },
    DefaultSetting {
        table: "wm",
        key: "stroke",
        value: "0",
        value_type: "integer",
    },
    DefaultSetting {
        table: "wm",
        key: "stroke_color",
        value: "#7dd3fc",
        value_type: "string",
    },
    DefaultSetting {
        table: "wm",
        key: "stroke_size",
        value: "1",
        value_type: "integer",
    },
    DefaultSetting {
        table: "bootloader",
        key: "timeout",
        value: "5",
        value_type: "integer",
    },
    DefaultSetting {
        table: "bootloader",
        key: "default_entry",
        value: "vamora",
        value_type: "string",
    },
    DefaultSetting {
        table: "statusbar",
        key: "size",
        value: "30",
        value_type: "integer",
    },
    DefaultSetting {
        table: "statusbar",
        key: "transparency",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "dock",
        key: "position",
        value: "bottom",
        value_type: "string",
    },
    DefaultSetting {
        table: "keyboard",
        key: "layout",
        value: "us",
        value_type: "string",
    },
    DefaultSetting {
        table: "keyboard",
        key: "layouts",
        value: "us",
        value_type: "string",
    },
    DefaultSetting {
        table: "keyboard",
        key: "variant",
        value: "",
        value_type: "string",
    },
    DefaultSetting {
        table: "keyboard",
        key: "options",
        value: "",
        value_type: "string",
    },
    DefaultSetting {
        table: "keyboard",
        key: "model",
        value: "pc105",
        value_type: "string",
    },
    DefaultSetting {
        table: "keyboard",
        key: "startmenu_key",
        value: "super",
        value_type: "string",
    },

    DefaultSetting {
        table: "accessibility",
        key: "high_contrast",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "accessibility",
        key: "large_text",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "accessibility",
        key: "cursor_size",
        value: "1",
        value_type: "integer",
    },
    DefaultSetting {
        table: "accessibility",
        key: "reduce_motion",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "accessibility",
        key: "screen_reader",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "sound",
        key: "mode",
        value: "sound",
        value_type: "string",
    },
    DefaultSetting {
        table: "sound",
        key: "notification_sounds",
        value: "true",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "sound",
        key: "touch_sounds",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "sound",
        key: "touch_vibration",
        value: "true",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "sound",
        key: "vibration_intensity",
        value: "50",
        value_type: "integer",
    },
    DefaultSetting {
        table: "region",
        key: "country",
        value: "",
        value_type: "string",
    },
    DefaultSetting {
        table: "updates",
        key: "auto_install",
        value: "true",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "ai",
        key: "vano_enabled",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "ai",
        key: "key_enabled",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "screentime",
        key: "enabled",
        value: "false",
        value_type: "boolean",
    },
    DefaultSetting {
        table: "security",
        key: "biometrics",
        value: "none",
        value_type: "string",
    },
    DefaultSetting {
        table: "privacy",
        key: "notice_reviewed",
        value: "false",
        value_type: "boolean",
    },
];

pub fn is_core_database(name: &str) -> bool {
    CORE_DATABASES.contains(&name)
}

pub fn tables_for_database(name: &str) -> &'static [&'static str] {
    match name {
        VAMIFY_DATABASE => &VAMIFY_TABLES,
        SETTINGS_DATABASE => &SETTINGS_TABLES,
        _ => &[],
    }
}

pub fn database_for_table(table: &str) -> Option<&'static str> {
    if VAMIFY_TABLES.contains(&table) {
        Some(VAMIFY_DATABASE)
    } else if SETTINGS_TABLES.contains(&table) {
        Some(SETTINGS_DATABASE)
    } else {
        None
    }
}

pub fn initialize_database(
    path: &Path,
    database: &str,
    seed_defaults: bool,
) -> Result<(), DatabaseError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let connection = Connection::open(path)?;
    ensure_schema(&connection, database)?;

    if seed_defaults {
        let defaults = defaults_for_database(database);
        for setting in &defaults {
            let sql = format!(
                "INSERT OR IGNORE INTO {} (setting_key, value, value_type) VALUES (?1, ?2, ?3)",
                quote_identifier(setting.table)
            );
            connection.execute(&sql, (&setting.key, &setting.value, &setting.value_type))?;
        }
    }

    Ok(())
}

/// Moves settings out of the old layout into settings.db, once.
/// Old layout: accessibility.db, plus display, keyboard and bootloader tables inside vamify.db.
/// Values already in settings.db win; old values win over factory defaults.
pub fn migrate_legacy_databases(directory: &Path) -> Result<(), DatabaseError> {
    let legacy_accessibility = directory.join(LEGACY_ACCESSIBILITY_DATABASE);
    let vamify = directory.join(VAMIFY_DATABASE);
    let moved_from_vamify = ["display", "keyboard", "bootloader"];

    let vamify_has_legacy = vamify.is_file()
        && list_tables(&vamify)?
            .iter()
            .any(|table| moved_from_vamify.contains(&table.as_str()));
    if !legacy_accessibility.is_file() && !vamify_has_legacy {
        return Ok(());
    }

    let target = directory.join(SETTINGS_DATABASE);
    let connection = Connection::open(&target)?;
    ensure_schema(&connection, SETTINGS_DATABASE)?;
    let copy = |source: &Path, tables: &[&str]| -> Result<(), DatabaseError> {
        let source_connection = open_read_only(source)?;
        let existing = list_tables(source)?;
        for table in tables {
            if !existing.iter().any(|name| name == table) {
                continue;
            }
            let sql = format!(
                "SELECT setting_key, value, value_type FROM {}",
                quote_identifier(table)
            );
            let mut statement = source_connection.prepare(&sql)?;
            let rows = statement
                .query_map([], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            let insert = format!(
                "INSERT OR IGNORE INTO {} (setting_key, value, value_type) VALUES (?1, ?2, ?3)",
                quote_identifier(table)
            );
            for (key, value, value_type) in rows {
                connection.execute(&insert, (&key, &value, &value_type))?;
            }
        }
        Ok(())
    };
    if legacy_accessibility.is_file() {
        copy(&legacy_accessibility, &["accessibility"])?;
    }
    if vamify_has_legacy {
        copy(&vamify, &moved_from_vamify)?;
    }
    drop(connection);

    if vamify_has_legacy {
        let connection = Connection::open(&vamify)?;
        for table in moved_from_vamify {
            connection.execute_batch(&format!("DROP TABLE IF EXISTS {}", quote_identifier(table)))?;
        }
    }
    if legacy_accessibility.is_file() {
        fs::remove_file(&legacy_accessibility)?;
    }
    Ok(())
}

pub fn ensure_schema(connection: &Connection, database: &str) -> Result<(), DatabaseError> {
    for table in tables_for_database(database) {
        ensure_setting_table(connection, table)?;
    }
    Ok(())
}

pub fn ensure_setting_table(connection: &Connection, table: &str) -> Result<(), DatabaseError> {
    let sql = format!(
        "CREATE TABLE IF NOT EXISTS {} (
            setting_key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL,
            value_type TEXT NOT NULL CHECK(value_type IN ('string', 'integer', 'boolean', 'real'))
        )",
        quote_identifier(table)
    );
    connection.execute_batch(&sql)?;
    Ok(())
}

pub fn open_read_only(path: &Path) -> Result<Connection, DatabaseError> {
    Ok(Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )?)
}

pub fn list_tables(path: &Path) -> Result<Vec<String>, DatabaseError> {
    let connection = open_read_only(path)?;
    let mut statement = connection.prepare(
        "SELECT name FROM sqlite_master
         WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
         ORDER BY name",
    )?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut tables = Vec::new();
    for row in rows {
        tables.push(row?);
    }
    Ok(tables)
}

pub fn read_settings(path: &Path, tables: &[String]) -> Result<Vec<Setting>, DatabaseError> {
    let connection = open_read_only(path)?;
    let mut settings = Vec::new();
    for table in tables {
        if !table_exists(&connection, table)? {
            continue;
        }
        let sql = format!(
            "SELECT setting_key, value, value_type FROM {} ORDER BY setting_key",
            quote_identifier(table)
        );
        let mut statement = connection.prepare(&sql)?;
        let rows = statement.query_map([], |row| {
            Ok(Setting {
                table: table.clone(),
                key: row.get(0)?,
                value: row.get(1)?,
                value_type: row.get(2)?,
            })
        })?;
        for row in rows {
            settings.push(row?);
        }
    }
    Ok(settings)
}

#[cfg(test)]
pub fn read_all_settings(path: &Path) -> Result<Vec<Setting>, DatabaseError> {
    let tables = list_tables(path)?;
    read_settings(path, &tables)
}

pub fn setting_from_default(table: &str, key: &str) -> Option<(&'static str, &'static str)> {
    ALL_DEFAULTS
        .iter()
        .find(|setting| setting.table == table && setting.key == key)
        .map(|setting| (setting.value, setting.value_type))
}

pub fn validate_setting_value(
    database: &str,
    table: &str,
    key: &str,
    value: &str,
) -> Result<&'static str, DatabaseError> {
    let builtin_setting =
        (database_for_table(table) == Some(database)).then(|| setting_from_default(table, key));
    let Some((_, value_type)) = builtin_setting.flatten() else {
        if is_core_database(database) {
            return Err(DatabaseError::InvalidSetting(format!(
                "{table}.{key} is not a registered setting for {database}"
            )));
        }
        return Ok(infer_value_type(table, key, value));
    };

    let type_error = || {
        Err(DatabaseError::InvalidSetting(format!(
            "{table}.{key} expects a {value_type} value, got '{value}'"
        )))
    };
    match value_type {
        "boolean" if value != "true" && value != "false" => return type_error(),
        "integer" if value.parse::<i64>().is_err() => return type_error(),
        "real" if value.parse::<f64>().is_err() => return type_error(),
        _ => {}
    }

    let invalid = |message: &str| {
        Err(DatabaseError::InvalidSetting(format!(
            "{table}.{key} = '{value}' {message}"
        )))
    };
    match (table, key) {
        ("appearance", "theme") if !matches!(value, "light" | "dark" | "system") => {
            invalid("must be one of: light, dark, system")
        }
        ("appearance", key)
            if matches!(
                key,
                "accent_color"
                    | "primary_color"
                    | "secondary_color"
                    | "surface_color"
                    | "text_color"
                    | "success_color"
                    | "warning_color"
                    | "error_color"
            ) && !is_hex_color(value) =>
        {
            invalid("must be a #RRGGBB or #RRGGBBAA color")
        }
        ("appearance", "osbanner") if !matches!(value, "0" | "1") => {
            invalid("must be 0 or 1")
        }
        ("appearance", "panel_style") if !matches!(value, "normal" | "blur" | "tint" | "accent") => {
            invalid("must be one of: normal, blur, tint, accent")
        }
        ("appearance", "font_size") => bounded_integer(value, 8, 72, table, key),
        // 1.0 = 100%; the compositor clamps to the same range
        ("display", "scale") => match value.parse::<f64>() {
            Ok(v) if (0.75..=3.0).contains(&v) => Ok("real"),
            _ => invalid("must be a number from 0.75 to 3"),
        },
        // percent of the icon: 1 = almost square, 100 = full circle
        ("icons", "corner_radius") => bounded_integer(value, 1, 100, table, key),
        ("icons", "style") if !matches!(value, "normal" | "light" | "dark" | "single_color") => {
            invalid("must be one of: normal, light, dark, single_color")
        }
        ("icons", "bg_color" | "stroke_color") if !is_hex_color(value) => {
            invalid("must be a #RRGGBB or #RRGGBBAA color")
        }
        ("homescreen", "grid") if !is_grid_size(value) => {
            invalid("must use the WIDTHxHEIGHT format, for example 4x6")
        }
        ("homescreen", "icon_size") => bounded_integer(value, 16, 256, table, key),
        ("lockscreen", "idle_seconds" | "screen_off_seconds") => min_integer(value, 0, table, key),
        ("lockscreen", "clock" | "date" | "shortcuts") if !matches!(value, "0" | "1") => invalid("must be 0 or 1"),
        ("lockscreen", "clock_style") if !matches!(value, "digital" | "analog") => {
            invalid("must be one of: digital, analog")
        }
        ("notifications", "position") if !matches!(value, "top-right" | "top-left" | "top-center") => {
            invalid("must be one of: top-right, top-left, top-center")
        }
        ("wm", "focus_mode") if !matches!(value, "click" | "sloppy" | "focus") => {
            invalid("must be one of: click, sloppy, focus")
        }
        ("wm", "mode") if !matches!(value, "monocle" | "master-stack" | "stacking" | "tiling" | "overview" | "recents") => {
            invalid("must be one of: monocle, master-stack, stacking, tiling, overview, recents")
        }
        ("wm", "corner_radius_top_left" | "corner_radius_top_right" | "corner_radius_bottom_left" | "corner_radius_bottom_right") => {
            min_integer(value, 0, table, key)
        }
        ("wm", "stroke") if !matches!(value, "0" | "1") => invalid("must be 0 or 1"),
        ("wm", "stroke_color") if !is_hex_color(value) => invalid("must be a #RRGGBB or #RRGGBBAA color"),
        ("wm", "stroke_size") => min_integer(value, 0, table, key),
        ("bootloader", "timeout") => bounded_integer(value, 0, 60, table, key),
        ("statusbar", "size") => min_integer(value, 29, table, key),
        ("homescreen", "unlock_animation") | ("startmenu", "animation") => min_integer(value, 1, table, key),
        ("dock", "position") if !matches!(value, "top" | "bottom" | "left" | "right") => {
            invalid("must be one of: top, bottom, left, right")
        }
        ("keyboard", "layout") if !is_xkb_token(value) => {
            invalid("must be a valid XKB layout name, for example us or fr")
        }
        ("keyboard", "layouts") if !is_xkb_layout_list(value) => {
            invalid("must be a comma-separated list of XKB layout names, for example us,fr")
        }
        ("keyboard", "startmenu_key") if !is_startmenu_key(value) => {
            invalid("must be one of: super, ctrl, alt, alt+space, ctrl+space, copilot, menu, pause, scrolllock, f13-f24, launch1-launch9, none")
        }
        ("keyboard", "variant" | "options" | "model") if !is_xkb_value(value) => {
            invalid("contains characters that are not valid in an XKB value")
        }
        ("accessibility", "cursor_size") => bounded_integer(value, 1, 4, table, key),
        ("appearance", "cursor_theme") if !crate::cursor::valid_id(value) => {
            invalid("must be the name of a cursor theme folder")
        }
        ("sound", "mode") if !matches!(value, "sound" | "vibrate" | "silent") => {
            invalid("must be one of: sound, vibrate, silent")
        }
        ("sound", "vibration_intensity") => bounded_integer(value, 1, 100, table, key),
        ("region", "country") if !(value.is_empty() || (value.len() == 2 && value.bytes().all(|c| c.is_ascii_uppercase()))) => {
            invalid("must be a two-letter ISO country code such as DZ, or empty")
        }
        ("security", "biometrics") if !matches!(value, "none" | "howdy" | "fingerprint") => {
            invalid("must be one of: none, howdy, fingerprint")
        }
        _ => Ok(value_type),
    }
}

/// Keys that can open the start menu (read by the Althyn compositor and bar).
fn is_startmenu_key(value: &str) -> bool {
    let numbered = |prefix: &str, range: std::ops::RangeInclusive<u32>| {
        value.strip_prefix(prefix).and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| range.contains(&n))
    };
    matches!(
        value,
        "super" | "ctrl" | "alt" | "alt+space" | "ctrl+space" | "copilot" | "menu" | "pause" | "scrolllock" | "none"
    ) || numbered("f", 13..=24)
        || numbered("launch", 1..=9)
}

pub fn infer_value_type(table: &str, key: &str, value: &str) -> &'static str {
    if let Some((_, value_type)) = setting_from_default(table, key) {
        return value_type;
    }
    if value == "true" || value == "false" {
        "boolean"
    } else if value.parse::<i64>().is_ok() {
        "integer"
    } else if value.parse::<f64>().is_ok() {
        "real"
    } else {
        "string"
    }
}

/// An integer of at least `minimum`, with no upper limit.
fn min_integer(value: &str, minimum: i64, table: &str, key: &str) -> Result<&'static str, DatabaseError> {
    match value.parse::<i64>() {
        Ok(number) if number >= minimum => Ok("integer"),
        Ok(number) => Err(DatabaseError::InvalidSetting(format!(
            "{table}.{key} must be at least {minimum}, got {number}"
        ))),
        Err(_) => Err(DatabaseError::InvalidSetting(format!(
            "{table}.{key} expects an integer value, got '{value}'"
        ))),
    }
}

fn bounded_integer(
    value: &str,
    minimum: i64,
    maximum: i64,
    table: &str,
    key: &str,
) -> Result<&'static str, DatabaseError> {
    let Ok(number) = value.parse::<i64>() else {
        return Err(DatabaseError::InvalidSetting(format!(
            "{table}.{key} expects an integer value, got '{value}'"
        )));
    };
    if !(minimum..=maximum).contains(&number) {
        return Err(DatabaseError::InvalidSetting(format!(
            "{table}.{key} must be between {minimum} and {maximum}, got {number}"
        )));
    }
    Ok("integer")
}

fn is_hex_color(value: &str) -> bool {
    matches!(value.len(), 4 | 5 | 7 | 9)
        && value.starts_with('#')
        && value[1..]
            .chars()
            .all(|character| character.is_ascii_hexdigit())
}

/// `WIDTHxHEIGHT` of whole numbers, nothing more. How big a grid is sensible depends on the device,
/// so limits belong to the Settings app, not here.
fn is_grid_size(value: &str) -> bool {
    let is_number = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
    value
        .split_once('x')
        .is_some_and(|(width, height)| is_number(width) && is_number(height))
}

fn is_xkb_token(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "_+-".contains(character))
}

fn is_xkb_layout_list(value: &str) -> bool {
    !value.is_empty() && value.split(',').all(is_xkb_token)
}

fn is_xkb_value(value: &str) -> bool {
    value
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || "_+:-,()".contains(character))
}

pub fn write_user_setting(
    paths: &SettingsPaths,
    database: &str,
    table: &str,
    key: &str,
    value: &str,
) -> Result<(), DatabaseError> {
    let value_type = validate_setting_value(database, table, key, value)?;
    fs::create_dir_all(&paths.user_settings)?;
    let path = paths.user_database(database);
    initialize_database(&path, database, false)?;
    let connection = Connection::open(path)?;
    ensure_setting_table(&connection, table)?;
    let sql = format!(
        "INSERT INTO {} (setting_key, value, value_type) VALUES (?1, ?2, ?3)
         ON CONFLICT(setting_key) DO UPDATE SET value = excluded.value, value_type = excluded.value_type",
        quote_identifier(table)
    );
    connection.execute(&sql, (key, value, value_type))?;
    Ok(())
}

pub fn write_system_setting(
    paths: &SettingsPaths,
    database: &str,
    table: &str,
    key: &str,
    value: &str,
) -> Result<(), DatabaseError> {
    let value_type = validate_setting_value(database, table, key, value)?;
    fs::create_dir_all(&paths.system_settings)?;
    let path = paths.system_database(database);
    initialize_database(&path, database, false)?;
    let connection = Connection::open(path)?;
    ensure_setting_table(&connection, table)?;
    let sql = format!(
        "INSERT INTO {} (setting_key, value, value_type) VALUES (?1, ?2, ?3)
         ON CONFLICT(setting_key) DO UPDATE SET value = excluded.value, value_type = excluded.value_type",
        quote_identifier(table)
    );
    connection.execute(&sql, (key, value, value_type))?;
    Ok(())
}

pub fn delete_user_setting(
    paths: &SettingsPaths,
    database: &str,
    table: &str,
    key: &str,
) -> Result<bool, DatabaseError> {
    let path = paths.user_database(database);
    if !path.is_file() {
        return Ok(false);
    }
    let connection = Connection::open(path)?;
    if !table_exists(&connection, table)? {
        return Ok(false);
    }
    let sql = format!(
        "DELETE FROM {} WHERE setting_key = ?1",
        quote_identifier(table)
    );
    Ok(connection.execute(&sql, [key])? > 0)
}

pub fn reset_system_setting(
    paths: &SettingsPaths,
    database: &str,
    table: &str,
    key: &str,
) -> Result<bool, DatabaseError> {
    let path = paths.system_database(database);
    if !path.is_file() {
        return Ok(false);
    }
    let connection = Connection::open(path)?;
    if !table_exists(&connection, table)? {
        return Ok(false);
    }

    let sql = format!(
        "DELETE FROM {} WHERE setting_key = ?1",
        quote_identifier(table)
    );
    let removed = connection.execute(&sql, [key])? > 0;
    if let Some((default_value, value_type)) = setting_from_default(table, key) {
        let sql = format!(
            "INSERT OR IGNORE INTO {} (setting_key, value, value_type) VALUES (?1, ?2, ?3)",
            quote_identifier(table)
        );
        connection.execute(&sql, (key, default_value, value_type))?;
    }
    Ok(removed)
}

pub fn effective_settings(
    paths: &SettingsPaths,
    database: &str,
) -> Result<Vec<Setting>, DatabaseError> {
    let mut merged = BTreeMap::<String, Setting>::new();
    let tables = tables_for_display(paths, database)?;

    let system_path = paths.system_database(database);
    if system_path.is_file() {
        for setting in read_settings(&system_path, &tables)? {
            merged.insert(format!("{}.{}", setting.table, setting.key), setting);
        }
    }

    let user_path = paths.user_database(database);
    if user_path.is_file() {
        for setting in read_settings(&user_path, &tables)? {
            merged.insert(format!("{}.{}", setting.table, setting.key), setting);
        }
    }

    Ok(merged.into_values().collect())
}

pub fn layer_settings(
    paths: &SettingsPaths,
    database: &str,
) -> Result<(Vec<Setting>, Vec<Setting>), DatabaseError> {
    let tables = tables_for_display(paths, database)?;
    let system = if paths.system_database(database).is_file() {
        read_settings(&paths.system_database(database), &tables)?
    } else {
        Vec::new()
    };
    let user = if paths.user_database(database).is_file() {
        read_settings(&paths.user_database(database), &tables)?
    } else {
        Vec::new()
    };
    Ok((system, user))
}

pub fn discover_databases(paths: &SettingsPaths) -> Result<BTreeSet<String>, DatabaseError> {
    let mut names = BTreeSet::new();
    for root in [&paths.system_settings, &paths.user_settings] {
        collect_databases(root, root, &mut names)?;
    }
    Ok(names)
}

pub fn sync_user_defaults(paths: &SettingsPaths) -> Result<(), DatabaseError> {
    let mut databases = BTreeSet::new();
    databases.extend(CORE_DATABASES.iter().map(|name| (*name).to_string()));
    databases.extend(discover_databases(paths)?);

    for database in databases {
        let system_path = paths.system_database(&database);
        if !system_path.is_file() {
            continue;
        }

        let tables = list_tables(&system_path)?;
        let settings = read_settings(&system_path, &tables)?;
        if settings.is_empty() {
            continue;
        }

        let user_path = paths.user_database(&database);
        initialize_database(&user_path, &database, false)?;
        let connection = Connection::open(user_path)?;
        for setting in settings {
            ensure_setting_table(&connection, &setting.table)?;
            let sql = format!(
                "INSERT OR IGNORE INTO {} (setting_key, value, value_type) VALUES (?1, ?2, ?3)",
                quote_identifier(&setting.table)
            );
            connection.execute(&sql, (&setting.key, &setting.value, &setting.value_type))?;
        }
    }
    Ok(())
}

fn collect_databases(
    root: &Path,
    directory: &Path,
    names: &mut BTreeSet<String>,
) -> Result<(), DatabaseError> {
    if !directory.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_databases(root, &path, names)?;
        } else if path.is_file() && path.extension().is_some_and(|extension| extension == "db") {
            if let Ok(relative) = path.strip_prefix(root) {
                let name = relative.to_string_lossy().replace('\\', "/");
                if crate::config::normalize_database_name(&name).is_ok() {
                    names.insert(name);
                }
            }
        }
    }
    Ok(())
}

pub fn tables_for_display(
    paths: &SettingsPaths,
    database: &str,
) -> Result<Vec<String>, DatabaseError> {
    let mut tables = BTreeSet::new();
    for table in tables_for_database(database) {
        tables.insert((*table).to_string());
    }

    for path in [
        paths.system_database(database),
        paths.user_database(database),
    ] {
        if path.is_file() {
            for table in list_tables(&path)? {
                tables.insert(table);
            }
        }
    }

    Ok(tables.into_iter().collect())
}

pub fn table_exists(connection: &Connection, table: &str) -> Result<bool, DatabaseError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [table],
        |row| row.get(0),
    )?)
}

pub fn required_database_tables(database: &str) -> &'static [&'static str] {
    tables_for_database(database)
}

fn defaults_for_database(database: &str) -> Vec<DefaultSetting> {
    ALL_DEFAULTS
        .iter()
        .filter(|setting| database_for_table(setting.table) == Some(database))
        .copied()
        .collect()
}

fn quote_identifier(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn initialization_creates_expected_schema_and_defaults() {
        let directory = tempdir().unwrap();
        let path = directory.path().join(VAMIFY_DATABASE);
        initialize_database(&path, VAMIFY_DATABASE, true).unwrap();
        let mut tables = list_tables(&path).unwrap();
        let mut expected = VAMIFY_TABLES
            .iter()
            .map(|table| table.to_string())
            .collect::<Vec<_>>();
        tables.sort();
        expected.sort();
        assert_eq!(tables, expected);
        let settings = read_all_settings(&path).unwrap();
        assert_eq!(settings.len(), 55);
        assert!(settings.iter().any(|setting| {
            setting.table == "statusbar" && setting.key == "size" && setting.value == "30"
        }));
        assert!(settings.iter().any(|setting| {
            setting.table == "appearance" && setting.key == "osbanner" && setting.value == "0"
        }));
        assert!(settings.iter().any(|setting| {
            setting.table == "icons" && setting.key == "style" && setting.value == "normal"
        }));
    }

    #[test]
    fn sound_settings_are_registered_and_validated() {
        let ok = |k: &str, v: &str| validate_setting_value(SETTINGS_DATABASE, "sound", k, v).is_ok();
        assert!(ok("mode", "vibrate") && ok("mode", "silent") && ok("mode", "sound"));
        assert!(!ok("mode", "loud"));
        assert!(ok("vibration_intensity", "1") && ok("vibration_intensity", "100"));
        assert!(!ok("vibration_intensity", "0") && !ok("vibration_intensity", "101"));
        assert!(!ok("no_such_key", "1"));
        let directory = tempdir().unwrap();
        let path = directory.path().join(SETTINGS_DATABASE);
        initialize_database(&path, SETTINGS_DATABASE, true).unwrap();
        let settings = read_all_settings(&path).unwrap();
        assert!(settings.iter().any(|s| s.table == "sound" && s.key == "mode" && s.value == "sound"));
        assert_eq!(settings.iter().filter(|s| s.table == "sound").count(), 5);
    }

    #[test]
    fn legacy_layout_is_migrated_into_settings_db() {
        let directory = tempdir().unwrap();
        let old_a11y = directory.path().join(LEGACY_ACCESSIBILITY_DATABASE);
        let connection = Connection::open(&old_a11y).unwrap();
        ensure_setting_table(&connection, "accessibility").unwrap();
        connection
            .execute("INSERT INTO accessibility VALUES ('cursor_size', '3', 'integer')", [])
            .unwrap();
        drop(connection);
        let vamify = directory.path().join(VAMIFY_DATABASE);
        let connection = Connection::open(&vamify).unwrap();
        ensure_setting_table(&connection, "keyboard").unwrap();
        ensure_setting_table(&connection, "appearance").unwrap();
        connection
            .execute("INSERT INTO keyboard VALUES ('layout', 'fr', 'string')", [])
            .unwrap();
        drop(connection);

        migrate_legacy_databases(directory.path()).unwrap();
        assert!(!old_a11y.exists());
        let settings = directory.path().join(SETTINGS_DATABASE);
        initialize_database(&settings, SETTINGS_DATABASE, true).unwrap();
        let all = read_all_settings(&settings).unwrap();
        let get = |t: &str, k: &str| {
            all.iter().find(|s| s.table == t && s.key == k).map(|s| s.value.clone())
        };
        assert_eq!(get("accessibility", "cursor_size").as_deref(), Some("3"));
        assert_eq!(get("keyboard", "layout").as_deref(), Some("fr"));
        assert_eq!(get("display", "scale").as_deref(), Some("1.0"));
        let left = list_tables(&vamify).unwrap();
        assert_eq!(left, vec!["appearance"]);
        // running again changes nothing
        migrate_legacy_databases(directory.path()).unwrap();
    }

    #[test]
    fn read_only_database_can_be_checked_without_writing() {
        let directory = tempdir().unwrap();
        let path = directory.path().join(SETTINGS_DATABASE);
        initialize_database(&path, SETTINGS_DATABASE, true).unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&path, permissions).unwrap();
        let mut tables = list_tables(&path).unwrap();
        tables.sort();
        assert_eq!(tables, vec!["accessibility", "ai", "bootloader", "display", "keyboard", "privacy", "region", "screentime", "security", "sound", "updates"]);
    }

    #[test]
    fn invalid_builtin_values_are_rejected() {
        let directory = tempdir().unwrap();
        let paths = SettingsPaths::for_directories(
            directory.path().join("etc/VamoraSys/settings"),
            directory.path().join("home/.VamoraSys/settings"),
            directory.path().join("etc/VamoraSys"),
        );

        let error = write_user_setting(
            &paths,
            VAMIFY_DATABASE,
            "appearance",
            "theme",
            "dfsuijsdrfijh",
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("must be one of: light, dark, system"));

        assert!(
            write_user_setting(&paths, VAMIFY_DATABASE, "dock", "position", "diagonal",).is_err()
        );
        assert!(write_user_setting(&paths, VAMIFY_DATABASE, "icons", "style", "outline",).is_err());
        assert!(
            write_user_setting(&paths, VAMIFY_DATABASE, "icons", "bg_color", "not-a-color",)
                .is_err()
        );
        assert!(
            write_user_setting(&paths, VAMIFY_DATABASE, "icons", "bg_color", "#12ab34",).is_ok()
        );
        assert!(
            write_user_setting(&paths, VAMIFY_DATABASE, "icons", "stroke_color", "#abc",).is_ok()
        );
        // icon corner radius is a percentage: 1..=100
        for (v, ok) in [("0", false), ("1", true), ("50", true), ("100", true), ("101", false)] {
            assert_eq!(
                write_user_setting(&paths, VAMIFY_DATABASE, "icons", "corner_radius", v).is_ok(),
                ok,
                "icons.corner_radius = {v}"
            );
        }
        for (v, ok) in [("0.5", false), ("0.75", true), ("1.25", true), ("3", true), ("3.5", false), ("big", false)] {
            assert_eq!(
                write_user_setting(&paths, SETTINGS_DATABASE, "display", "scale", v).is_ok(),
                ok,
                "display.scale = {v}"
            );
        }
        assert!(write_user_setting(&paths, VAMIFY_DATABASE, "statusbar", "size", "28",).is_err());
        assert!(write_user_setting(&paths, VAMIFY_DATABASE, "statusbar", "size", "500",).is_ok());
        assert!(write_user_setting(&paths, VAMIFY_DATABASE, "startmenu", "animation", "0",).is_err());
        assert!(write_user_setting(&paths, VAMIFY_DATABASE, "startmenu", "animation", "12",).is_ok());
        assert!(write_user_setting(
            &paths,
            VAMIFY_DATABASE,
            "appearance",
            "accent_color",
            "#7c3aed",
        )
        .is_ok());
        // appearance.osbanner is a plain 0/1 toggle with no GUI control
        for (v, ok) in [("0", true), ("1", true), ("2", false), ("-1", false), ("true", false), ("", false)] {
            assert_eq!(
                write_user_setting(&paths, VAMIFY_DATABASE, "appearance", "osbanner", v).is_ok(),
                ok,
                "appearance.osbanner = {v:?}"
            );
        }
    }

    #[test]
    fn homescreen_grid_takes_any_number_x_number_and_nothing_else() {
        // any size works: the Settings app decides what is sensible for a device
        for ok in [
            "4x6", "1x1", "12x12", "13x6", "20x20", "100x100", "0x6", "04x06",
        ] {
            assert!(
                validate_setting_value(VAMIFY_DATABASE, "homescreen", "grid", ok).is_ok(),
                "{ok} should be valid"
            );
        }
        for bad in [
            "4X6", "4,6", "4x6x1", " 4x6", "4x6 ", "4x", "x6", "x", "", "4x-6", "-4x6", "+4x6",
            "4×6", "4 x 6", "4.5x6", "axb",
        ] {
            let error = validate_setting_value(VAMIFY_DATABASE, "homescreen", "grid", bad)
                .unwrap_err()
                .to_string();
            assert!(error.contains("WIDTHxHEIGHT"), "{bad}: {error}");
            assert!(!error.contains("from 1 to 12"), "{bad}: {error}");
        }
    }

    #[test]
    fn notification_position_is_validated() {
        let ok = |v: &str| validate_setting_value(VAMIFY_DATABASE, "notifications", "position", v).is_ok();
        assert!(ok("top-right") && ok("top-left") && ok("top-center"));
        assert!(!ok("bottom-right") && !ok("center") && !ok(""));
    }

    #[test]
    fn wm_mode_corners_and_stroke_are_validated() {
        let ok = |k: &str, v: &str| validate_setting_value(VAMIFY_DATABASE, "wm", k, v).is_ok();
        for m in ["monocle", "master-stack", "stacking", "tiling", "overview", "recents"] {
            assert!(ok("mode", m), "{m}");
        }
        for m in ["Tiling", "floating", "", "master_stack"] {
            assert!(!ok("mode", m), "{m}");
        }
        for k in ["corner_radius_top_left", "corner_radius_top_right", "corner_radius_bottom_left", "corner_radius_bottom_right", "stroke_size"] {
            assert!(ok(k, "0") && ok(k, "40"), "{k}");
            assert!(!ok(k, "-1") && !ok(k, "abc") && !ok(k, "1.5"), "{k}");
        }
        assert!(ok("stroke", "0") && ok("stroke", "1"));
        assert!(!ok("stroke", "2") && !ok("stroke", "true") && !ok("stroke", "-1"));
        assert!(ok("stroke_color", "#7dd3fc") && ok("stroke_color", "#7dd3fcaa"));
        assert!(!ok("stroke_color", "7dd3fc") && !ok("stroke_color", "red"));
    }

    #[test]
    fn first_boot_settings_are_registered_and_validated() {
        for (t, k, ok, bad) in [
            ("region", "country", "DZ", "dz"),
            ("security", "biometrics", "howdy", "iris"),
            ("updates", "auto_install", "false", "maybe"),
            ("ai", "vano_enabled", "true", "1"),
            ("ai", "key_enabled", "true", "yes"),
            ("screentime", "enabled", "true", "on"),
            ("privacy", "notice_reviewed", "true", "ok"),
        ] {
            assert!(validate_setting_value(SETTINGS_DATABASE, t, k, ok).is_ok(), "{t}.{k}={ok}");
            assert!(validate_setting_value(SETTINGS_DATABASE, t, k, bad).is_err(), "{t}.{k}={bad}");
            assert!(database_for_table(t) == Some(SETTINGS_DATABASE));
        }
        assert!(validate_setting_value(SETTINGS_DATABASE, "region", "country", "").is_ok());
        assert!(validate_setting_value(SETTINGS_DATABASE, "display", "scale", "1.25").is_ok());
    }
}
