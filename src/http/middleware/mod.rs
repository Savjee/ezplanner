mod embedding;
mod handle_inertia_requests;
mod ingress;
mod mcp_token;
mod own_origin;

pub use embedding::allow_embedding;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use ingress::{ingress_path, reload_within_ingress};
pub use mcp_token::require_mcp_token;
pub use own_origin::recognize_own_origin;
