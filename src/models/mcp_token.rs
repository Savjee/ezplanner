use laravel::model::{create, model, update};
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

/// A token an agent sends to `/mcp`. Only its hash is stored, so the token itself is shown once.
#[model]
pub struct McpToken {
    pub id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl McpToken {
    /// Create a token, returning it with the plain token to hand to the agent.
    pub async fn issue(name: &str) -> laravel::Result<(Self, String)> {
        let plain = format!("ezp_{}", str::random(40));
        let token = create!(McpToken {
            name,
            token_hash: hash(&plain)
        })
        .await?;

        Ok((token, plain))
    }

    /// The token matching what an agent sent, marked as used just now.
    pub async fn authenticate(plain: &str) -> laravel::Result<Option<Self>> {
        let Some(mut token) = Self::first_where(Self::token_hash.eq(hash(plain))).await? else {
            return Ok(None);
        };

        update!(token {
            last_used_at: laravel::now()
        })
        .await?;

        Ok(Some(token))
    }

    pub async fn newest_first() -> laravel::Result<Vec<Self>> {
        Self::query().order_by(Self::id.desc()).get().await
    }
}

fn hash(plain: &str) -> String {
    hex::encode(Sha256::digest(plain))
}
