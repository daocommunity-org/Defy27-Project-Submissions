//! Strict YouTube HTTPS URL validator and normalizer (`https://www.youtube.com/watch?v=<id>`).

use openidconnect::url::Url;

use crate::utils::validation::validate_https_url;

fn is_valid_video_id(id: &str) -> bool {
    id.len() == 11
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Validates an HTTPS YouTube link (`youtube.com/watch?v=`, `youtube.com/shorts/`, or `youtu.be/`)
/// with an exact 11-character video ID and normalizes it to `https://www.youtube.com/watch?v=<id>`.
pub fn normalize_youtube_url(raw: &str) -> Result<String, &'static str> {
    let checked = validate_https_url(raw)?;
    let parsed = Url::parse(&checked).map_err(|_| "Must be a valid YouTube HTTPS URL")?;
    if parsed.port().is_some() {
        return Err("YouTube URL must not specify a custom port");
    }
    let host = parsed
        .host_str()
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    let video_id = match host.as_str() {
        "youtu.be" => {
            let mut segs = parsed.path_segments().into_iter().flatten();
            let id = segs.next().unwrap_or_default();
            if segs.any(|s| !s.is_empty()) {
                return Err("Invalid youtu.be video URL");
            }
            id.to_string()
        }
        "youtube.com" | "www.youtube.com" | "m.youtube.com" => {
            let path = parsed.path();
            if path == "/watch" {
                let mut v_params = parsed.query_pairs().filter(|(k, _)| k == "v");
                let first = v_params
                    .next()
                    .map(|(_, v)| v.into_owned())
                    .unwrap_or_default();
                if v_params.next().is_some() {
                    return Err("YouTube URL must not contain duplicate v parameters");
                }
                first
            } else if let Some(rest) = path.strip_prefix("/shorts/") {
                let id = rest.trim_end_matches('/');
                if id.contains('/') {
                    return Err("Invalid YouTube Shorts URL");
                }
                id.to_string()
            } else {
                return Err("Must be a YouTube watch, Shorts, or youtu.be video URL");
            }
        }
        _ => return Err("Demo video URL must be hosted on youtube.com or youtu.be"),
    };

    if !is_valid_video_id(&video_id) {
        return Err("YouTube URL must contain a valid 11-character video ID");
    }

    Ok(format!("https://www.youtube.com/watch?v={video_id}"))
}
