//! Checks whether a project and its sponsor applications satisfy all required-on-submit rules.

use crate::dto::v1::projects::{GalleryImageDto, TechStackDto};
use crate::errors::FieldError;
use crate::models::{project_sponsor_applications, projects};

/// Collects every missing or incomplete required field across Steps 1–5.
pub fn collect_submission_readiness_errors(
    project: &projects::Model,
    sponsor_apps: &[project_sponsor_applications::Model],
) -> Vec<FieldError> {
    let mut errors = Vec::new();
    let req_err = |path: &str, message: &str| FieldError {
        path: path.to_string(),
        code: "required".to_string(),
        message: message.to_string(),
    };

    // Step 1: Basics & Story.
    match project.name.as_deref().map(str::trim) {
        Some(n) if n.chars().count() >= 3 => {}
        Some(_) => errors.push(FieldError {
            path: "name".to_string(),
            code: "length".to_string(),
            message: "Must be between 3 and 80 characters".to_string(),
        }),
        None => errors.push(req_err("name", "Project name is required")),
    }
    if project
        .tagline
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
    {
        errors.push(req_err("tagline", "Short tagline is required"));
    }
    if project
        .description
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
    {
        errors.push(req_err("description", "Project description is required"));
    }
    if project
        .how_its_made
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
    {
        errors.push(req_err("howItsMade", "How it's made section is required"));
    }

    // Step 2: Tracks & Links.
    if project.main_track_id.is_none() {
        errors.push(req_err("mainTrackId", "Main track selection is required"));
    }
    if project
        .source_code_url
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
    {
        errors.push(req_err("sourceCodeUrl", "Source code URL is required"));
    }
    if project
        .live_demo_url
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
    {
        errors.push(req_err("liveDemoUrl", "Live demo URL is required"));
    }

    // Step 3: Media.
    if project
        .logo_url
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
    {
        errors.push(req_err("logoUrl", "Project logo image is required"));
    }
    if project
        .cover_image_url
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
    {
        errors.push(req_err("coverImageUrl", "Cover image is required"));
    }
    let gallery: Vec<GalleryImageDto> =
        serde_json::from_value(project.gallery_images.clone()).unwrap_or_default();
    if gallery.len() < 3 {
        errors.push(req_err(
            "galleryImages",
            "At least 3 gallery screenshots are required",
        ));
    }
    if project
        .demo_video_url
        .as_deref()
        .is_none_or(|s| s.trim().is_empty())
    {
        errors.push(req_err(
            "demoVideoUrl",
            "YouTube demo video URL is required",
        ));
    }

    // Step 4: Tech Stack & Chains.
    let tech_stack: TechStackDto =
        serde_json::from_value(project.tech_stack.clone()).unwrap_or_default();
    if tech_stack.languages.is_empty() {
        errors.push(req_err(
            "techStack.languages",
            "At least 1 programming language is required",
        ));
    }
    let chains: Vec<String> = serde_json::from_value(project.chains.clone()).unwrap_or_default();
    if chains.is_empty() {
        errors.push(req_err("chains", "At least 1 target chain is required"));
    }

    // Step 5: Sponsor Track Applications (each opted-in sponsor app must be complete).
    for (idx, app) in sponsor_apps.iter().enumerate() {
        let prefix = format!("sponsorApplications[{idx}]");
        if app
            .integration_explanation
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
        {
            errors.push(req_err(
                &format!("{prefix}.integrationExplanation"),
                "Sponsor integration explanation is required",
            ));
        }
        let code_urls: Vec<String> =
            serde_json::from_value(app.code_reference_urls.clone()).unwrap_or_default();
        if code_urls.is_empty() {
            errors.push(req_err(
                &format!("{prefix}.codeReferenceUrls"),
                "At least 1 code reference URL is required",
            ));
        }
        if app.feedback_rating.is_none() {
            errors.push(req_err(
                &format!("{prefix}.feedbackRating"),
                "Sponsor feedback rating (1-10) is required",
            ));
        }
        if app
            .feedback_comment
            .as_deref()
            .is_none_or(|s| s.trim().is_empty())
        {
            errors.push(req_err(
                &format!("{prefix}.feedbackComment"),
                "Sponsor feedback comment is required",
            ));
        }
    }

    errors
}
