ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS submitted_snapshot jsonb NULL;

UPDATE projects p
SET submitted_snapshot = jsonb_build_object(
    'submittedRevision', p.revision,
    'submittedAt', p.submitted_at,
    'name', p.name,
    'slug', p.slug,
    'tagline', p.tagline,
    'description', p.description,
    'howItsMade', p.how_its_made,
    'mainTrackId', p.main_track_id,
    'sourceCodeUrl', p.source_code_url,
    'liveDemoUrl', p.live_demo_url,
    'pitchDeckUrl', p.pitch_deck_url,
    'logoUrl', p.logo_url,
    'coverImageUrl', p.cover_image_url,
    'galleryImages', p.gallery_images,
    'demoVideoUrl', p.demo_video_url,
    'techStack', p.tech_stack,
    'chains', p.chains,
    'deployments', p.deployments,
    'sponsorApplications', COALESCE((
        SELECT jsonb_agg(
            jsonb_build_object(
                'id', psa.id,
                'trackId', psa.track_id,
                'integrationExplanation', psa.integration_explanation,
                'codeReferenceUrls', psa.code_reference_urls,
                'feedbackRating', psa.feedback_rating,
                'feedbackComment', psa.feedback_comment
            )
            ORDER BY psa.created_at ASC
        )
        FROM project_sponsor_applications psa
        WHERE psa.project_id = p.id
    ), '[]'::jsonb)
)
WHERE p.status = 'SUBMITTED'
  AND p.submitted_snapshot IS NULL;
