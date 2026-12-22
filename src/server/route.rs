//! Functionality for generating dynamic routes for new committees

use color_eyre::eyre;
use sha2::{Digest, Sha256};
use thiserror::Error;

const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz";

/// Errors returned by the `generate` function.
#[derive(Debug, Error)]
pub enum GenerateError {
    /// Returned when filling `nonce` with random bytes fails.
    #[error("failed to fill nonce: {0}")]
    Entropy(String),

    /// Returned when indexing into a slice fails.
    #[error("index {0} out of bounds")]
    IndexOutOfBounds(usize),

    /// Returned when a remainder operation fails.
    #[error("invalid remainder operation")]
    InvalidRemainder,
}

/// Generates a new random route based on a committees information.
/// The output will be unique if given the same input twice as it relies on external state for seed generation.
pub fn generate(
    template: &str,
    name: &str,
    topic: &str,
    conference: &str,
) -> Result<String, eyre::Error> {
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

            let candidate = *seed
                .get(current_index)
                .ok_or_else(|| eyre::Error::from(GenerateError::IndexOutOfBounds(current_index)))?;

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
