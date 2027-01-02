//! Best-effort post-commit cleanup for replaced or removed media objects in R2/S3.

use std::collections::HashSet;

use crate::state::AppState;

/// Deletes any object URL in `old_urls` that is no longer referenced in `keep_urls`
/// and strictly belongs to this application's configured storage bucket.
///
/// Must only be called **after** the database transaction committing the URL change
/// succeeds. Errors are logged and swallowed so transient storage hiccups never
/// fail an already-committed update.
pub async fn delete_unreferenced_urls(
    state: &AppState,
    old_urls: Vec<String>,
    keep_urls: &[Option<&str>],
) {
    let Some(storage) = state.storage.as_ref() else {
        return;
    };

    let kept: HashSet<&str> = keep_urls.iter().flatten().copied().collect();
    let mut deleted: HashSet<String> = HashSet::new();

    for old_url in old_urls {
        if kept.contains(old_url.as_str()) {
            continue;
        }
        let Some(key) = storage.object_key_from_public_url(&old_url) else {
            continue;
        };
        if !deleted.insert(key.to_string()) {
            continue;
        }
        if let Err(err) = storage.delete_object(key).await {
            eprintln!("WARN: failed to delete unreferenced media object key={key}: {err}");
        }
    }
}
