//! Lazily constructed clients shared by artwork commands.

use std::path::PathBuf;
use std::sync::Arc;

use crate::artwork::client::SteamGridDbClient;
use crate::artwork::steam_store::{OfficialArtworkClient, SteamStoreClient};

use super::ArtworkState;

impl ArtworkState {
    pub(super) fn grid_client(&self) -> Result<&SteamGridDbClient, String> {
        if let Some(client) = self.grid_client.get() {
            return Ok(client);
        }
        let client = SteamGridDbClient::production().map_err(|error| error.to_string())?;
        Ok(self.grid_client.get_or_init(|| client))
    }

    pub(super) fn store_client(&self) -> Result<&SteamStoreClient, String> {
        if let Some(client) = self.store_client.get() {
            return Ok(client);
        }
        let client = SteamStoreClient::production().map_err(|error| error.to_string())?;
        Ok(self.store_client.get_or_init(|| client))
    }

    pub(super) fn official_client(
        &self,
        cache_path: PathBuf,
    ) -> Result<Arc<OfficialArtworkClient>, String> {
        let mut cached = self
            .official_client
            .lock()
            .map_err(|_| "The artwork client lock is unavailable.".to_owned())?;
        if let Some((path, client)) = cached.as_ref()
            && path == &cache_path
        {
            return Ok(Arc::clone(client));
        }
        let client = Arc::new(
            OfficialArtworkClient::production(cache_path.clone())
                .map_err(|error| error.to_string())?,
        );
        *cached = Some((cache_path, Arc::clone(&client)));
        Ok(client)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_one_client_per_service_and_cache_path() {
        let state = ArtworkState::default();
        assert!(std::ptr::eq(
            state.grid_client().expect("grid client"),
            state.grid_client().expect("grid client")
        ));
        assert!(std::ptr::eq(
            state.store_client().expect("store client"),
            state.store_client().expect("store client")
        ));

        let directory = tempfile::TempDir::new().expect("temp directory");
        let path = directory.path().join("steam-pics.bin");
        let first = state.official_client(path.clone()).expect("official");
        let second = state.official_client(path).expect("official");
        assert!(Arc::ptr_eq(&first, &second));
    }
}
