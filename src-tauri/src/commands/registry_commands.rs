use crate::docker::registry;
use crate::utils::Result;

#[tauri::command]
pub async fn search_registry_cmd(
    query: String,
    limit: Option<u32>,
) -> Result<Vec<registry::RegistrySearchResult>> {
    registry::search_registry(&query, limit.unwrap_or(25)).await
}

#[tauri::command]
pub async fn get_registry_tags_cmd(
    image: String,
    page: Option<u32>,
    page_size: Option<u32>,
) -> Result<Vec<registry::RegistryTag>> {
    registry::get_registry_tags(&image, page.unwrap_or(1), page_size.unwrap_or(25)).await
}
