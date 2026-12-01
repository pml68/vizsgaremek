use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CategoryModel {
    id: Uuid,
    user_id: Option<Uuid>,
    name: String,
}
