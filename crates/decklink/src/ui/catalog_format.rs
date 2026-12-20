//! Shared catalog status labels and byte formatting.

use crate::catalog::CatalogStatus;

pub fn phase_label(status: &CatalogStatus) -> &'static str {
    match status.phase {
        "loading" => "Reading the cached catalog",
        "checking" => "Checking for catalog updates",
        "downloading" => "Downloading Steam catalog",
        "preparing" => "Preparing the local title index",
        "error" => "Catalog update failed",
        _ if status.refreshing => "Updating Steam catalog",
        "ready" => "Steam catalog ready",
        _ => "Waiting for the catalog",
    }
}

pub fn progress_amount(status: &CatalogStatus) -> Option<String> {
    if status.phase != "downloading" {
        return None;
    }
    if let Some(total) = status.total_bytes.filter(|total| *total > 0) {
        let percent = (status.downloaded_bytes as f64 / total as f64 * 100.0)
            .clamp(0.0, 100.0)
            .round() as u64;
        return Some(format!("{percent}%"));
    }
    (status.downloaded_bytes > 0)
        .then(|| format!("{} received", format_bytes(status.downloaded_bytes)))
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    if bytes == 0 {
        return "0 MB".to_owned();
    }
    let value = bytes as f64;
    if value < MIB {
        format!("{:.1} KB", value / KIB)
    } else {
        format!("{:.1} MB", value / MIB)
    }
}

pub fn grouped(value: usize) -> String {
    let digits = value.to_string();
    let mut output = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            output.push(',');
        }
        output.push(digit);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(phase: &'static str) -> CatalogStatus {
        CatalogStatus {
            ready: phase == "ready",
            count: 0,
            hash: None,
            checked_at: None,
            refreshing: phase != "ready",
            phase,
            downloaded_bytes: 0,
            total_bytes: None,
            last_error: None,
        }
    }

    #[test]
    fn reports_real_download_amounts_only_while_downloading() {
        let mut downloading = status("downloading");
        downloading.downloaded_bytes = 56;
        downloading.total_bytes = Some(112);
        assert_eq!(progress_amount(&downloading).as_deref(), Some("50%"));

        downloading.total_bytes = None;
        downloading.downloaded_bytes = 2 * 1024 * 1024;
        assert_eq!(
            progress_amount(&downloading).as_deref(),
            Some("2.0 MB received")
        );

        let checking = status("checking");
        assert_eq!(progress_amount(&checking), None);
    }

    #[test]
    fn formats_bytes_and_grouped_counts() {
        assert_eq!(format_bytes(0), "0 MB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(3 * 1024 * 1024), "3.0 MB");
        assert_eq!(grouped(117_213), "117,213");
    }
}
