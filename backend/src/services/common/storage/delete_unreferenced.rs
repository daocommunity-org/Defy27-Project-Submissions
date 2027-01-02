//! Best-effort post-commit cleanup for replaced or removed media objects in R2/S3.

use std::collections::HashSet;

use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, DbErr, Statement};

use crate::state::AppState;

/// Returns `true` if `url` is still referenced anywhere in `users`, `sponsors`,
/// or `projects` (`avatar_url`, `logo_url`, `cover_image_url`, or `gallery_images[].url`).
///
/// Fails closed (`Err` causes callers to skip deletion) so transient DB errors
/// never delete a live object referenced by another user or entity.
pub async fn is_media_url_referenced(db: &DatabaseConnection, url: &str) -> Result<bool, DbErr> {
    let stmt = Statement::from_sql_and_values(
        DatabaseBackend::Postgres,
        r#"
        SELECT EXISTS (
            SELECT 1 FROM users WHERE avatar_url = $1
            UNION ALL
            SELECT 1 FROM sponsors WHERE logo_url = $1
            UNION ALL
            SELECT 1 FROM projects
            WHERE logo_url = $1
               OR cover_image_url = $1
               OR EXISTS (
                   SELECT 1
                   FROM jsonb_array_elements(
                       CASE
                           WHEN jsonb_typeof(gallery_images) = 'array' THEN gallery_images
                           ELSE '[]'::jsonb
                       END
                   ) AS item
                   WHERE item->>'url' = $1
               )
               OR submitted_snapshot->>'logoUrl' = $1
               OR submitted_snapshot->>'coverImageUrl' = $1
               OR EXISTS (
                   SELECT 1
                   FROM jsonb_array_elements(
                       CASE
                           WHEN jsonb_typeof(submitted_snapshot->'galleryImages') = 'array'
                               THEN submitted_snapshot->'galleryImages'
                           ELSE '[]'::jsonb
                       END
                   ) AS snap_item
                   WHERE snap_item->>'url' = $1
               )
        ) AS in_use
        "#,
        [url.to_string().into()],
    );

    let row = db.query_one_raw(stmt).await?;
    Ok(row
        .and_then(|r| r.try_get::<bool>("", "in_use").ok())
        .unwrap_or(true))
}

/// Deletes any object URL in `old_urls` that is no longer referenced in `keep_urls`,
/// is not referenced by any row in `users`, `sponsors`, or `projects`, and strictly
/// belongs to this application's configured storage bucket.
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
        match is_media_url_referenced(&state.db, &old_url).await {
            Ok(true) => continue,
            Ok(false) => {}
            Err(err) => {
                eprintln!(
                    "WARN: skipping media cleanup because reference check failed key={key}: {err}"
                );
                continue;
            }
        }
        if let Err(err) = storage.delete_object(key).await {
            eprintln!("WARN: failed to delete unreferenced media object key={key}: {err}");
        }
    }
}
