//! Laravel Sanctum's personal access token format, so tokens soul issued keep
//! working after cutover and new ones look the same (spec §4.2).

use laravel::model::create;
use sha2::{Digest, Sha256};

use crate::models::{PersonalAccessToken, User};

/// soul's tokens are morphed to the PHP class name; new rows keep it so old and
/// new tokens stay indistinguishable.
pub const TOKENABLE_TYPE: &str = "App\\Models\\User";

/// 40 random alphanumerics followed by their crc32b checksum in lowercase hex,
/// like Sanctum's `createToken` with soul's empty `SANCTUM_TOKEN_PREFIX`.
pub fn generate_plain_token() -> String {
    let random = laravel::str::random(40);
    let checksum = crc32fast::hash(random.as_bytes());

    format!("{random}{checksum:08x}")
}

pub fn hash_token(plain: &str) -> String {
    hex::encode(Sha256::digest(plain.as_bytes()))
}

/// Stores a new token for `user` and returns the `"{id}|{plain}"` string the
/// client sends back as its Bearer token. Only the hash is stored.
pub async fn issue_token(user: &User, name: &str) -> laravel::Result<String> {
    let plain = generate_plain_token();
    let token = create!(PersonalAccessToken {
        tokenable_type: TOKENABLE_TYPE,
        tokenable_id: user.id,
        name: name,
        token: hash_token(&plain),
        abilities: serde_json::json!(["*"]),
    })
    .await?;

    Ok(format!("{}|{plain}", token.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_token_is_hex_sha256() {
        assert_eq!(
            hash_token("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn plain_token_ends_with_crc32_of_its_random_part() {
        let token = generate_plain_token();

        assert_eq!(token.len(), 48);
        let (random, checksum) = token.split_at(40);
        assert!(random.bytes().all(|b| b.is_ascii_alphanumeric()));
        assert_eq!(checksum, format!("{:08x}", crc32fast::hash(random.as_bytes())));
    }
}
