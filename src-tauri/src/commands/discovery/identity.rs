//! Optional PICS validation for local App ID hints.
//!
//! The scan itself never calls this command. A local App ID remains a hint
//! until the user asks for online validation.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::artwork::steam_store::{SteamPicsClient, SteamProductInfo};

use super::{DiscoveryState, load_cached_snapshot, lock_snapshot, save_cached_snapshot};
use crate::discovery::steam_validation::apply_products;
use crate::storage::steam_pics::STEAM_PICS_CACHE_FILE_NAME;

const MAX_REQUESTS: usize = 50;
const MAX_ROOT_CHARACTERS: usize = 4096;
const MAX_TARGETS: usize = 64;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamIdentityRequest {
    pub installation_id: String,
    pub app_id: u64,
    pub installation_root: String,
    #[serde(default)]
    pub targets: Vec<SteamIdentityTarget>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamIdentityTarget {
    pub id: String,
    pub relative_path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamIdentityValidation {
    pub installation_id: String,
    pub app_id: u64,
    pub validated: bool,
    pub name: Option<String>,
    pub app_type: Option<String>,
    pub launch_options: Vec<ValidatedLaunchOption>,
    pub evidence: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidatedLaunchOption {
    pub key: String,
    pub executable: Option<String>,
    /// Evidence only. DeckLink never applies this automatically.
    pub arguments: Option<String>,
    pub description: Option<String>,
    pub option_type: Option<String>,
    pub default: bool,
    pub matched_target_id: Option<String>,
    pub matched_relative_path: Option<String>,
}

#[tauri::command]
pub async fn validate_steam_identities(
    app: AppHandle,
    state: State<'_, DiscoveryState>,
    requests: Vec<SteamIdentityRequest>,
) -> Result<Vec<SteamIdentityValidation>, String> {
    if requests.is_empty() || requests.len() > MAX_REQUESTS {
        return Err("Select between one and fifty installations to validate.".to_owned());
    }
    for request in &requests {
        if request.app_id == 0 || request.app_id > u64::from(u32::MAX) {
            return Err("A local App ID is outside the Steam app range.".to_owned());
        }
        if request.installation_id.trim().is_empty()
            || request.installation_id.chars().count() > 200
            || request.installation_root.chars().count() > MAX_ROOT_CHARACTERS
            || request.targets.len() > MAX_TARGETS
        {
            return Err("An identity validation request is malformed.".to_owned());
        }
    }

    let app_ids: Vec<u64> = requests.iter().map(|request| request.app_id).collect();
    let client = SteamPicsClient::new(pics_cache_path(&app)?);
    let products = client
        .fetch_product_info(&app_ids)
        .await
        .map_err(|error| format!("Steam PICS validation is unavailable: {error}"))?;

    let requested_app_ids: BTreeMap<String, u64> = requests
        .iter()
        .map(|request| (request.installation_id.clone(), request.app_id))
        .collect();
    // The network fetch above is intentionally outside the snapshot lock. Only
    // the read-modify-write of the cached library is serialised with the scan
    // worker, so a slow PICS request never blocks a finished scan from saving.
    let _guard = lock_snapshot(&state.snapshot_lock)?;
    if let Some(mut snapshot) = load_cached_snapshot(&app)? {
        for installation in &mut snapshot.installations {
            if let Some(app_id) = requested_app_ids.get(&installation.id) {
                installation.identity.app_id = Some(*app_id);
            }
        }
        apply_products(&mut snapshot, &products);
        save_cached_snapshot(&app, &snapshot)?;
    }

    Ok(requests
        .into_iter()
        .map(|request| {
            let product = products.get(&request.app_id);
            validate_one(request, product)
        })
        .collect())
}

fn validate_one(
    request: SteamIdentityRequest,
    product: Option<&SteamProductInfo>,
) -> SteamIdentityValidation {
    let candidate_paths: Vec<String> = request
        .targets
        .iter()
        .map(|target| target.relative_path.clone())
        .collect();
    let launch_options: Vec<ValidatedLaunchOption> = product
        .map(|product| {
            product
                .launch_options
                .iter()
                .map(|option| {
                    let matched =
                        option.match_candidate(&request.installation_root, &candidate_paths);
                    ValidatedLaunchOption {
                        key: option.key.clone(),
                        executable: option.executable.clone(),
                        arguments: option.arguments.clone(),
                        description: option.description.clone(),
                        option_type: option.option_type.clone(),
                        default: option.is_default(),
                        matched_target_id: matched
                            .and_then(|index| request.targets.get(index))
                            .map(|target| target.id.clone()),
                        matched_relative_path: matched
                            .and_then(|index| request.targets.get(index))
                            .map(|target| target.relative_path.clone()),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let mut evidence = Vec::new();
    if let Some(product) = product {
        evidence.push("PICS product info validated the local App ID.".to_owned());
        if let Some(name) = &product.name {
            evidence.push(format!("PICS name: {name}"));
        }
        if let Some(app_type) = &product.app_type {
            evidence.push(format!("PICS app type: {app_type}"));
        }
        if launch_options
            .iter()
            .any(|option| option.matched_target_id.is_some())
        {
            evidence.push("PICS launch executable matched a local target.".to_owned());
        }
    } else {
        evidence.push("PICS did not return product info for this App ID.".to_owned());
    }

    SteamIdentityValidation {
        installation_id: request.installation_id,
        app_id: request.app_id,
        validated: product.is_some(),
        name: product.and_then(|product| product.name.clone()),
        app_type: product.and_then(|product| product.app_type.clone()),
        launch_options,
        evidence,
    }
}

fn pics_cache_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_cache_dir()
        .map_err(|error| format!("Could not resolve the app cache directory: {error}"))?;
    Ok(directory.join(STEAM_PICS_CACHE_FILE_NAME))
}
