use color_eyre::eyre;
use sha2::{Digest, Sha256};
use thiserror::Error;

const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz";

#[derive(Debug, Error)]
pub enum GenerateError {
    #[error("failed to fill nonce: {0}")]
    Entropy(String),

    #[error("index {index} out of bounds")]
    IndexOutOfBounds { index: usize, len: usize },

    #[error("invalid remainder operation")]
    InvalidRemainder { dividend: usize, divisor: usize },
}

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

            let candidate = *seed.get(current_index).ok_or_else(|| {
                eyre::Error::from(GenerateError::IndexOutOfBounds {
                    index: current_index,
                    len: seed.len(),
                })
            })?;

            if candidate < 234 {
                break candidate;
            }
        };

        let alphabet_len = ALPHABET.len();
        let letter_index = (byte as usize).checked_rem(alphabet_len).ok_or_else(|| {
            eyre::Error::from(GenerateError::InvalidRemainder {
                dividend: byte as usize,
                divisor: alphabet_len,
            })
        })?;

        let ch = *ALPHABET.get(letter_index).ok_or_else(|| {
            eyre::Error::from(GenerateError::IndexOutOfBounds {
                index: letter_index,
                len: ALPHABET.len(),
            })
        })? as char;

        out.push(ch);
    }

    Ok(out)
}
