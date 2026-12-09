//! Loopback-only discovery of Steam's CEF debugging endpoint.
//!
//! DeckLink never accepts a debugger address from the frontend. It probes the
//! known local ports, requires a `SharedJSContext`-shaped page target, and
//! rebuilds the WebSocket URL against loopback instead of trusting the host in
//! the advertised URL.

use std::time::Duration;

use reqwest::redirect::Policy;
use serde::Deserialize;
use url::Url;

use super::errors::LiveError;

const CDP_PORTS: [u16; 3] = [8080, 8081, 9222];
const PROBE_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_TARGETS_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CdpTarget {
    pub title: String,
    pub page_url: String,
    /// Always a loopback URL reconstructed from the endpoint port and path.
    pub websocket_url: Url,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredCdp {
    pub port: u16,
    pub endpoint: String,
    pub target: CdpTarget,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Discovery {
    pub discovered: Option<DiscoveredCdp>,
    pub reachable_ports: Vec<u16>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct CdpTargetWire {
    title: String,
    #[serde(rename = "type")]
    target_type: String,
    #[serde(default)]
    url: String,
    #[serde(default, rename = "webSocketDebuggerUrl")]
    websocket_url: String,
}

pub async fn discover() -> Discovery {
    let client = match cdp_http_client() {
        Ok(client) => client,
        Err(error) => {
            return Discovery {
                discovered: None,
                reachable_ports: Vec::new(),
                warnings: vec![error.message],
            };
        }
    };

    let mut reachable_ports = Vec::new();
    let mut warnings = Vec::new();

    for port in CDP_PORTS {
        let targets = match list_targets(&client, port).await {
            Ok(targets) => targets,
            Err(error) if error.code == "steam_invalid_response" => {
                reachable_ports.push(port);
                warnings.push(format!(
                    "A local debugger is listening on port {port}, but its target list was invalid."
                ));
                continue;
            }
            Err(_) => continue,
        };

        reachable_ports.push(port);
        let Some(target) = select_shared_target(&targets, port) else {
            warnings.push(format!(
                "A local debugger is listening on port {port}, but no Steam SharedJSContext target is present."
            ));
            continue;
        };

        return Discovery {
            discovered: Some(DiscoveredCdp {
                port,
                endpoint: format!("http://127.0.0.1:{port}"),
                target,
            }),
            reachable_ports,
            warnings,
        };
    }

    Discovery {
        discovered: None,
        reachable_ports,
        warnings,
    }
}

pub fn cdp_http_client() -> Result<reqwest::Client, LiveError> {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(Policy::none())
        .timeout(PROBE_TIMEOUT)
        .build()
        .map_err(|error| {
            LiveError::connection_failed(format!(
                "Could not prepare the local Steam connection: {error}"
            ))
        })
}

async fn list_targets(
    client: &reqwest::Client,
    port: u16,
) -> Result<Vec<CdpTargetWire>, LiveError> {
    let url = format!("http://127.0.0.1:{port}/json/list");
    let mut response = client.get(url).send().await.map_err(|error| {
        LiveError::connection_failed(format!("Could not reach Steam's local debugger: {error}"))
    })?;

    if !response.status().is_success() {
        return Err(LiveError::invalid_response(format!(
            "Steam's local debugger returned HTTP {}.",
            response.status().as_u16()
        )));
    }

    if response
        .content_length()
        .is_some_and(|length| length > MAX_TARGETS_BYTES as u64)
    {
        return Err(LiveError::response_too_large());
    }

    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| {
        LiveError::connection_failed(format!("Could not read Steam's target list: {error}"))
    })? {
        if body.len().saturating_add(chunk.len()) > MAX_TARGETS_BYTES {
            return Err(LiveError::response_too_large());
        }
        body.extend_from_slice(&chunk);
    }

    serde_json::from_slice(&body).map_err(|error| {
        LiveError::invalid_response(format!("Steam's target list could not be parsed: {error}"))
    })
}

fn select_shared_target(targets: &[CdpTargetWire], port: u16) -> Option<CdpTarget> {
    targets
        .iter()
        .filter_map(|target| {
            let score = shared_target_score(target)?;
            build_target(target, port).map(|target| (score, target))
        })
        .max_by_key(|(score, _)| *score)
        .map(|(_, target)| target)
}

fn shared_target_score(target: &CdpTargetWire) -> Option<u8> {
    if target.target_type != "page" {
        return None;
    }

    let title = target.title.trim();
    if title.eq_ignore_ascii_case("SharedJSContext") {
        return Some(2);
    }

    let lower = title.to_ascii_lowercase();
    let known_title = matches!(
        lower.as_str(),
        "steam shared context presented by valve™" | "steam" | "sp"
    );
    let steam_url = target.url.contains("steamloopback.host/routes/")
        || target.url.contains("steamloopback.host/index.html");

    (known_title && steam_url).then_some(1)
}

fn build_target(target: &CdpTargetWire, port: u16) -> Option<CdpTarget> {
    let advertised = Url::parse(target.websocket_url.trim()).ok()?;
    if advertised.scheme() != "ws" {
        return None;
    }
    if !advertised.path().starts_with("/devtools/page/") {
        return None;
    }
    if advertised
        .host_str()
        .is_some_and(|host| !matches!(host, "127.0.0.1" | "localhost" | "::1"))
    {
        return None;
    }

    let mut websocket_url = Url::parse(&format!("ws://127.0.0.1:{port}/")).ok()?;
    websocket_url.set_path(advertised.path());
    websocket_url.set_query(advertised.query());

    Some(CdpTarget {
        title: target.title.trim().to_owned(),
        page_url: target.url.trim().to_owned(),
        websocket_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wire(title: &str, target_type: &str, url: &str, ws: &str) -> CdpTargetWire {
        CdpTargetWire {
            title: title.to_owned(),
            target_type: target_type.to_owned(),
            url: url.to_owned(),
            websocket_url: ws.to_owned(),
        }
    }

    #[test]
    fn selects_the_exact_shared_context_target() {
        let targets = vec![
            wire(
                "Steam Big Picture Mode",
                "page",
                "about:blank",
                "ws://localhost:8080/devtools/page/big",
            ),
            wire(
                "SharedJSContext",
                "page",
                "https://steamloopback.host/routes/",
                "ws://localhost:8080/devtools/page/shared",
            ),
        ];

        let target = select_shared_target(&targets, 8080).expect("shared target");

        assert_eq!(target.title, "SharedJSContext");
        assert_eq!(
            target.websocket_url.as_str(),
            "ws://127.0.0.1:8080/devtools/page/shared"
        );
    }

    #[test]
    fn reconstructs_the_socket_on_the_discovered_loopback_port() {
        let targets = vec![wire(
            "SharedJSContext",
            "page",
            "https://steamloopback.host/routes/",
            "ws://localhost:9222/devtools/page/shared",
        )];

        let target = select_shared_target(&targets, 8081).expect("shared target");

        assert_eq!(
            target.websocket_url.as_str(),
            "ws://127.0.0.1:8081/devtools/page/shared"
        );
    }

    #[test]
    fn rejects_non_page_and_non_steam_targets() {
        let targets = vec![
            wire(
                "SharedJSContext",
                "service_worker",
                "https://steamloopback.host/routes/",
                "ws://localhost:8080/devtools/page/shared",
            ),
            wire(
                "SharedJSContext",
                "page",
                "https://example.invalid/",
                "wss://localhost:8080/devtools/page/shared",
            ),
        ];

        assert_eq!(select_shared_target(&targets, 8080), None);
    }

    #[test]
    fn accepts_a_known_steam_title_on_a_steam_url() {
        let targets = vec![wire(
            "Steam",
            "page",
            "https://steamloopback.host/routes/library",
            "ws://localhost:8080/devtools/page/shared",
        )];

        let target = select_shared_target(&targets, 8080).expect("fallback target");
        assert_eq!(target.title, "Steam");
    }
}
