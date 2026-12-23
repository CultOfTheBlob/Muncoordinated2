//! Functionality for creating and managing committees
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Creates a new committee in the server.
#[server]
pub async fn create_committee(
    /// Used to generate a route for the committee
    committee_info: CommitteeInfo,
) -> Result<String, ServerFnError> {
    let route = route::generate(&committee_info).map_err(|e| ServerFnError::new(e.to_string()))?;

    database::add_committee(&committee_info.name, &route)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(route)
}

/// Information about a committee
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitteeInfo {
    /// The committee template
    pub template: String,
    /// The committee name
    pub name: String,
    /// The committee topic
    pub topic: String,
    /// The conference name
    pub conference: String,
}

#[cfg(feature = "ssr")]
mod database {
    use color_eyre::eyre;
    use thiserror::Error;
    use tokio::{fs::OpenOptions, io::AsyncWriteExt as _};

    #[derive(Debug, Error)]
    enum Error {
        #[error("failed to get system data dir")]
        GetDataDir,
    }

    pub async fn add_committee(name: &str, route: &str) -> Result<(), eyre::Error> {
        let dir = dirs::data_dir()
            .ok_or_else(|| Error::GetDataDir)?
            .join("muncoordinated2");

        tokio::fs::create_dir_all(&dir).await?;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("routes.txt"))
            .await?;

        file.write_all(format!("{name}: {route}\n").as_bytes())
            .await?;

        file.flush().await?;

        Ok(())
    }
}

/// Functionality for generating dynamic routes for new committees
#[cfg(feature = "ssr")]
mod route {
    use crate::server::committee::CommitteeInfo;
    use color_eyre::eyre;
    use sha2::{Digest, Sha256};
    use thiserror::Error;

    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz";

    #[derive(Debug, Error)]
    enum GenerateError {
        #[error("failed to fill nonce: {0}")]
        Entropy(String),

        #[error("index {0} out of bounds")]
        IndexOutOfBounds(usize),

        #[error("invalid remainder operation")]
        InvalidRemainder,
    }

    /// Generates a new random route based on a committees information.
    /// The output will be unique if given the same input twice as it relies on external state for seed generation.
    pub fn generate(committee_info: &CommitteeInfo) -> Result<String, eyre::Error> {
        let template = &committee_info.template;
        let name = &committee_info.name;
        let topic = &committee_info.topic;
        let conference = &committee_info.conference;

        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce)
            .map_err(|err| eyre::Error::from(GenerateError::Entropy(format!("{err:?}"))))?;

        let mut hasher = Sha256::new();
        hasher.update(nonce);

        for string in [template, name, topic, conference] {
            hasher.update((string.len() as u64).to_le_bytes());
            hasher.update(string.as_bytes());
        }

        let mut seed = hasher.finalize();
        let mut out = String::with_capacity(11);
        let mut counter: u64 = 0;
        let mut index: usize = 0;

        for pos in 0..9 {
            if pos == 3 || pos == 6 {
                out.push('-');
            }

            let byte = loop {
                if index >= seed.len() {
                    counter = counter.saturating_add(1);

                    let mut block_hasher = Sha256::new();
                    block_hasher.update(seed);
                    block_hasher.update(counter.to_le_bytes());
                    seed = block_hasher.finalize();

                    index = 0;
                }

                let current_index = index;
                index = index.saturating_add(1);

                let candidate = *seed.get(current_index).ok_or_else(|| {
                    eyre::Error::from(GenerateError::IndexOutOfBounds(current_index))
                })?;

                if candidate < 234 {
                    break candidate;
                }
            };

            let alphabet_len = ALPHABET.len();
            let letter_index = (byte as usize)
                .checked_rem(alphabet_len)
                .ok_or_else(|| eyre::Error::from(GenerateError::InvalidRemainder))?;

            let ch = *ALPHABET
                .get(letter_index)
                .ok_or_else(|| eyre::Error::from(GenerateError::IndexOutOfBounds(letter_index)))?
                as char;

            out.push(ch);
        }

        Ok(out)
    }
}
