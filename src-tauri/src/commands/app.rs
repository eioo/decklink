use serde::Serialize;

/// Build information for the desktop shell. Steam writes are available only
/// through the live client and still require explicit confirmation.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub steam_writes_enabled: bool,
}

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        name: "DeckLink",
        version: env!("CARGO_PKG_VERSION"),
        steam_writes_enabled: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_live_writes_with_camel_case_fields() {
        let info = get_app_info();
        let json = serde_json::to_value(&info).expect("app info should serialize");

        assert_eq!(info.name, "DeckLink");
        assert!(info.steam_writes_enabled);
        assert_eq!(json["steamWritesEnabled"], true);
    }
}
