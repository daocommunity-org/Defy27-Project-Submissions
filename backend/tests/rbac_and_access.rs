//! Integration and adversarial tests for RBAC guards, typed extractors, `bootstrap_admin`,
//! sponsor organizations (`/api/v1/admin/sponsors`), and allowlist management (`/api/v1/admin/access`).

mod common;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::middleware::from_fn_with_state;
use axum::routing::get;
use project_submission::config::AppEnv;
use project_submission::middleware::rbac::{
    AdminUser, OcOrAdminUser, ParticipantUser, RequireRolesState, SponsorUser,
    require_admin_middleware, require_oc_or_admin_middleware, require_participant_middleware,
    require_roles_middleware, require_sponsor_middleware,
};
use project_submission::models::enums::PlatformRole;
use project_submission::models::{
    admin_login_allowlist, allowlist, audit_logs, sessions, sponsors,
};
use project_submission::routes::create_router;
use project_submission::services::common::bootstrap::{
    BootstrapAdminOptions, BootstrapAdminOutcome, bootstrap_admin,
};
use project_submission::state::AppState;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use serde_json::json;
use uuid::Uuid;

fn req_with_cookie(method: &str, uri: &str, session_token: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .body(Body::empty())
        .unwrap()
}

fn json_req(
    method: &str,
    uri: &str,
    session_token: &str,
    csrf_token: &str,
    payload: serde_json::Value,
) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", csrf_token)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(payload.to_string()))
        .unwrap()
}

async fn cleanup_allowlist_and_audits(db: &DatabaseConnection, access_ids: &[Uuid]) {
    if !access_ids.is_empty() {
        audit_logs::Entity::delete_many()
            .filter(audit_logs::Column::TargetId.is_in(access_ids.to_vec()))
            .exec(db)
            .await
            .unwrap();
        sessions::Entity::delete_many()
            .filter(sessions::Column::AllowlistId.is_in(access_ids.to_vec()))
            .exec(db)
            .await
            .unwrap();
        allowlist::Entity::delete_many()
            .filter(allowlist::Column::Id.is_in(access_ids.to_vec()))
            .exec(db)
            .await
            .unwrap();
    }
}

async fn cleanup_sponsors_and_audits(db: &DatabaseConnection, sponsor_ids: &[Uuid]) {
    if !sponsor_ids.is_empty() {
        audit_logs::Entity::delete_many()
            .filter(audit_logs::Column::TargetId.is_in(sponsor_ids.to_vec()))
            .exec(db)
            .await
            .unwrap();
        sponsors::Entity::delete_many()
            .filter(sponsors::Column::Id.is_in(sponsor_ids.to_vec()))
            .exec(db)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn rbac_middleware_and_typed_extractors_enforce_all_four_roles() {
    let (db, config) = common::setup_test_db().await;
    let state = AppState::new(db.clone(), config.clone());

    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let sponsor_fx = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let part_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let app = Router::new()
        .route(
            "/mw/admin",
            get(|| async { StatusCode::OK })
                .route_layer(from_fn_with_state(state.clone(), require_admin_middleware)),
        )
        .route(
            "/mw/staff",
            get(|| async { StatusCode::OK }).route_layer(from_fn_with_state(
                state.clone(),
                require_oc_or_admin_middleware,
            )),
        )
        .route(
            "/mw/sponsor",
            get(|| async { StatusCode::OK }).route_layer(from_fn_with_state(
                state.clone(),
                require_sponsor_middleware,
            )),
        )
        .route(
            "/mw/participant",
            get(|| async { StatusCode::OK }).route_layer(from_fn_with_state(
                state.clone(),
                require_participant_middleware,
            )),
        )
        .route(
            "/mw/custom",
            get(|| async { StatusCode::OK }).route_layer(from_fn_with_state(
                RequireRolesState::new(state.clone(), &[PlatformRole::Oc, PlatformRole::Sponsor]),
                require_roles_middleware,
            )),
        )
        .route(
            "/ex/admin",
            get(|AdminUser(_): AdminUser| async { StatusCode::OK }),
        )
        .route(
            "/ex/staff",
            get(|OcOrAdminUser(_): OcOrAdminUser| async { StatusCode::OK }),
        )
        .route(
            "/ex/sponsor",
            get(|s: SponsorUser| async move { s.sponsor_id.to_string() }),
        )
        .route(
            "/ex/participant",
            get(|ParticipantUser(_): ParticipantUser| async { StatusCode::OK }),
        )
        .with_state(state.clone());

    let tokens = [
        ("admin", admin_fx.session_token.as_str()),
        ("oc", oc_fx.session_token.as_str()),
        ("sponsor", sponsor_fx.session_token.as_str()),
        ("participant", part_fx.session_token.as_str()),
    ];

    let matrix = [
        ("/mw/admin", [true, false, false, false]),
        ("/mw/staff", [true, true, false, false]),
        ("/mw/sponsor", [false, false, true, false]),
        ("/mw/participant", [false, false, false, true]),
        ("/mw/custom", [false, true, true, false]),
        ("/ex/admin", [true, false, false, false]),
        ("/ex/staff", [true, true, false, false]),
        ("/ex/sponsor", [false, false, true, false]),
        ("/ex/participant", [false, false, false, true]),
    ];

    // Unauthenticated must always return 401.
    for (path, _) in matrix {
        let req = Request::builder().uri(path).body(Body::empty()).unwrap();
        let (status, _, _) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "unauth path {path}");
    }

    for (path, expected) in matrix {
        for (idx, (label, tok)) in tokens.iter().enumerate() {
            let (status, _, body) =
                common::send(app.clone(), req_with_cookie("GET", path, tok)).await;
            let want = if expected[idx] {
                StatusCode::OK
            } else {
                StatusCode::FORBIDDEN
            };
            assert_eq!(status, want, "path={path} role={label}");
            if path == "/ex/sponsor" && expected[idx] {
                assert_eq!(body, sponsor_fx.sponsor.as_ref().unwrap().id.to_string());
            }
        }
    }

    // Verify /api/v1/auth/me exposes role & sponsorId for SPONSOR and omits sponsorId for ADMIN.
    let api = create_router(state);
    let (status, _, body) = common::send(
        api.clone(),
        req_with_cookie("GET", "/api/v1/auth/me", &admin_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let json = common::parse_json(&body);
    assert_eq!(json["role"], "ADMIN");
    assert!(json.get("sponsorId").is_none());

    let (status, _, body) = common::send(
        api,
        req_with_cookie("GET", "/api/v1/auth/me", &sponsor_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let json = common::parse_json(&body);
    assert_eq!(json["role"], "SPONSOR");
    assert_eq!(
        json["sponsorId"],
        sponsor_fx.sponsor.as_ref().unwrap().id.to_string()
    );

    part_fx.cleanup(&db).await;
    sponsor_fx.cleanup(&db).await;
    oc_fx.cleanup(&db).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn bootstrap_admin_handles_create_idempotency_conflict_and_audited_rotation() {
    let (db, config) = common::setup_test_db().await;
    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let part_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let app = create_router(AppState::new(db.clone(), config));

    // Same active email is idempotent.
    let same = bootstrap_admin(
        &db,
        BootstrapAdminOptions {
            email: admin_fx.user.email.to_uppercase(),
            rotate: false,
            reason: None,
        },
    )
    .await
    .unwrap();
    assert!(matches!(same, BootstrapAdminOutcome::AlreadyConfigured(_)));

    // Different email without --rotate fails closed.
    let new_email = format!("rotated-admin-{}@example.com", Uuid::new_v4());
    assert!(
        bootstrap_admin(
            &db,
            BootstrapAdminOptions {
                email: new_email.clone(),
                rotate: false,
                reason: None,
            },
        )
        .await
        .is_err()
    );

    // Email already holding an active allowlist role is rejected (dual-role protection).
    assert!(
        bootstrap_admin(
            &db,
            BootstrapAdminOptions {
                email: part_fx.user.email.clone(),
                rotate: true,
                reason: Some("Attempt dual role".into()),
            },
        )
        .await
        .is_err()
    );

    // --rotate without --reason fails validation.
    assert!(
        bootstrap_admin(
            &db,
            BootstrapAdminOptions {
                email: new_email.clone(),
                rotate: true,
                reason: Some("   ".into()),
            },
        )
        .await
        .is_err()
    );

    // --rotate with reason succeeds, resets user_id, revokes active admin sessions, and writes audit log.
    let rotation_reason = format!("Annual admin handover {}", Uuid::new_v4());
    let rotated = bootstrap_admin(
        &db,
        BootstrapAdminOptions {
            email: new_email.clone(),
            rotate: true,
            reason: Some(rotation_reason.clone()),
        },
    )
    .await
    .unwrap();
    match rotated {
        BootstrapAdminOutcome::Rotated {
            new_email: actual_new,
            revoked_sessions,
            ..
        } => {
            assert_eq!(actual_new, new_email);
            assert!(revoked_sessions >= 1);
        }
        other => panic!("expected Rotated, got {other:?}"),
    }

    // --rotate with the SAME email must also rotate (unbind user_id + write audit log).
    let same_rotate_reason = format!("Force session reset {}", Uuid::new_v4());
    let same_rotated = bootstrap_admin(
        &db,
        BootstrapAdminOptions {
            email: new_email.clone(),
            rotate: true,
            reason: Some(same_rotate_reason.clone()),
        },
    )
    .await
    .unwrap();
    assert!(matches!(
        same_rotated,
        BootstrapAdminOutcome::Rotated { .. }
    ));

    let row = admin_login_allowlist::Entity::find_by_id(true)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert!(row.user_id.is_none());
    assert_eq!(row.email, new_email);

    // Old admin session is immediately invalid.
    let (status, _, _) = common::send(
        app,
        req_with_cookie("GET", "/api/v1/auth/me", &admin_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Clean up scoped ADMIN_ROTATED audit logs written with actor_id = None.
    audit_logs::Entity::delete_many()
        .filter(audit_logs::Column::Action.eq("ADMIN_ROTATED"))
        .filter(audit_logs::Column::Reason.is_in([rotation_reason, same_rotate_reason]))
        .exec(&db)
        .await
        .unwrap();

    part_fx.cleanup(&db).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn sponsors_api_enforces_admin_writes_oc_reads_and_edge_cases() {
    let (db, config) = common::setup_test_db().await;
    let state = AppState::new(db.clone(), config.clone());
    let app = create_router(state);

    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let sponsor_fx = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let part_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let mut created_sponsor_ids = Vec::new();
    let org_name = format!("Solana Labs {}", Uuid::new_v4());

    // OC, SPONSOR, and PARTICIPANT cannot create sponsor orgs.
    for fx in [&oc_fx, &sponsor_fx, &part_fx] {
        let (status, headers, _) = common::send(
            app.clone(),
            json_req(
                "POST",
                "/api/v1/admin/sponsors",
                &fx.session_token,
                &fx.csrf_token,
                json!({ "name": &org_name }),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    }

    // SPONSOR and PARTICIPANT cannot list sponsor orgs.
    for fx in [&sponsor_fx, &part_fx] {
        let (status, _, _) = common::send(
            app.clone(),
            req_with_cookie("GET", "/api/v1/admin/sponsors", &fx.session_token),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    // Invalid URL scheme rejected (422).
    let (status, _, body) = common::send(
        app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/sponsors",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "name": &org_name,
                "logoUrl": "javascript:alert(1)",
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "VALIDATION_FAILED"
    );

    // ADMIN creates sponsor org (201) with audit columns populated.
    let (status, headers, body) = common::send(
        app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/sponsors",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "name": format!("  {org_name}  "),
                "logoUrl": "https://cdn.example.com/logo.png",
                "description": "Web3 sponsor",
                "websiteUrl": "https://solana.example.com",
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    let created = common::parse_json(&body);
    let sid = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    created_sponsor_ids.push(sid);
    assert_eq!(created["name"], org_name);
    assert_eq!(created["createdBy"], admin_fx.user.id.to_string());
    assert!(created["updatedBy"].is_null());

    // Duplicate name (case/whitespace insensitive) returns 409.
    let (status, _, _) = common::send(
        app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/sponsors",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": org_name.to_uppercase() }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // OC can list and get the created sponsor org.
    let (status, _, body) = common::send(
        app.clone(),
        req_with_cookie(
            "GET",
            &format!("/api/v1/admin/sponsors?q={}", org_name.replace(' ', "%20")),
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let list_json = common::parse_json(&body);
    assert_eq!(list_json["items"].as_array().unwrap().len(), 1);
    assert_eq!(list_json["items"][0]["id"], sid.to_string());

    let (status, _, body) = common::send(
        app.clone(),
        req_with_cookie(
            "GET",
            &format!("/api/v1/admin/sponsors/{sid}"),
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(common::parse_json(&body)["id"], sid.to_string());

    // OC cannot PATCH sponsor org (403).
    let (status, _, _) = common::send(
        app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/sponsors/{sid}"),
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "description": "Unauthorized edit" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // ADMIN updates sponsor org and clears logoUrl to null; updatedBy is recorded.
    let (status, _, body) = common::send(
        app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/sponsors/{sid}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "logoUrl": null, "description": "Updated desc" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let updated = common::parse_json(&body);
    assert!(updated["logoUrl"].is_null());
    assert_eq!(updated["description"], "Updated desc");
    assert_eq!(updated["updatedBy"], admin_fx.user.id.to_string());

    // Empty PATCH fails validation (422).
    let (status, _, _) = common::send(
        app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/sponsors/{sid}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Non-ASCII case-only self-rename must succeed (not false 409).
    let cafe_name = format!("café {}", Uuid::new_v4());
    let (status, _, body) = common::send(
        app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/sponsors",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": &cafe_name }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let cafe_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
    created_sponsor_ids.push(cafe_id);

    let (status, _, body) = common::send(
        app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/sponsors/{cafe_id}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": cafe_name.to_uppercase() }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(common::parse_json(&body)["name"], cafe_name.to_uppercase());

    // Missing CSRF header on admin write is rejected with 403 CSRF_INVALID.
    let (status, _, body) = common::send(
        app.clone(),
        req_with_cookie("POST", "/api/v1/admin/sponsors", &admin_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(common::parse_json(&body)["error"]["code"], "CSRF_INVALID");

    // Huge page offset returns 422 VALIDATION_FAILED instead of overflowing to 500.
    let (status, _, _) = common::send(
        app.clone(),
        req_with_cookie(
            "GET",
            &format!("/api/v1/admin/sponsors?page={}&limit=25", u64::MAX),
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Search query q > 200 chars returns 422 VALIDATION_FAILED scoped to `q`.
    let long_q = "a".repeat(201);
    let (status, _, body) = common::send(
        app.clone(),
        req_with_cookie(
            "GET",
            &format!("/api/v1/admin/sponsors?q={long_q}"),
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let q_err = common::parse_json(&body);
    assert_eq!(q_err["error"]["code"], "VALIDATION_FAILED");
    assert!(
        q_err["error"]["fields"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["path"] == "q")
    );

    // Invalid UUID path returns fail-closed JSON 400 envelope (no Axum plain-text leak).
    let (status, _, body) = common::send(
        app,
        req_with_cookie(
            "GET",
            "/api/v1/admin/sponsors/not-a-uuid",
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let err_json = common::parse_json(&body);
    assert_eq!(err_json["error"]["code"], "BAD_REQUEST");
    assert_eq!(err_json["error"]["message"], "Invalid request payload");

    cleanup_sponsors_and_audits(&db, &created_sponsor_ids).await;
    part_fx.cleanup(&db).await;
    sponsor_fx.cleanup(&db).await;
    oc_fx.cleanup(&db).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn access_api_enforces_hierarchy_sponsor_rules_revocation_and_import() {
    let (db, config) = common::setup_test_db().await;
    let prod_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let part_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let mut created_access_ids = Vec::new();
    let mut created_sponsor_ids = Vec::new();

    // ADMIN creates a sponsor org first.
    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/sponsors",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("Acme Sponsor {}", Uuid::new_v4()) }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let sponsor_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
    created_sponsor_ids.push(sponsor_id);

    // Edge cases: SPONSOR without sponsorId (422), nonexistent sponsorId (404), PARTICIPANT with sponsorId (422), ADMIN role (422).
    let edge_cases = [
        (
            json!({ "email": format!("s1-{}@example.com", Uuid::new_v4()), "role": "SPONSOR" }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            json!({ "email": format!("s2-{}@example.com", Uuid::new_v4()), "role": "SPONSOR", "sponsorId": Uuid::new_v4() }),
            StatusCode::NOT_FOUND,
        ),
        (
            json!({ "email": format!("p1-{}@example.com", Uuid::new_v4()), "role": "PARTICIPANT", "sponsorId": sponsor_id }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            json!({ "email": format!("a1-{}@example.com", Uuid::new_v4()), "role": "ADMIN" }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ];
    for (payload, expected_status) in edge_cases {
        let (status, _, _) = common::send(
            prod_app.clone(),
            json_req(
                "POST",
                "/api/v1/admin/access",
                &oc_fx.session_token,
                &oc_fx.csrf_token,
                payload,
            ),
        )
        .await;
        assert_eq!(status, expected_status);
    }

    // Adding an email that matches the active root ADMIN returns 409 CONFLICT.
    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "email": &admin_fx.user.email, "role": "PARTICIPANT" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // OC cannot appoint an OC (403), cannot filter ?role=OC (403).
    let oc_candidate_email = format!("new-oc-{}@example.com", Uuid::new_v4());
    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access",
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "email": &oc_candidate_email, "role": "OC" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        prod_app.clone(),
        req_with_cookie("GET", "/api/v1/admin/access?role=OC", &oc_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Invalid query param returns fail-closed JSON 400 (never plain text).
    let (status, _, body) = common::send(
        prod_app.clone(),
        req_with_cookie("GET", "/api/v1/admin/access?page=abc", &oc_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        common::parse_json(&body)["error"]["message"],
        "Invalid request payload"
    );

    // ADMIN appoints an OC (201).
    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "email": &oc_candidate_email, "role": "OC" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let new_oc_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
    created_access_ids.push(new_oc_id);

    // OC list NEVER reveals OC entries.
    let (status, _, body) = common::send(
        prod_app.clone(),
        req_with_cookie(
            "GET",
            "/api/v1/admin/access?limit=100",
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let oc_list = common::parse_json(&body)["items"]
        .as_array()
        .unwrap()
        .clone();
    assert!(oc_list.iter().all(|row| row["role"] != "OC"));

    // OC cannot edit email, revoke, restore, or change role of an OC row (403).
    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/access/{new_oc_id}/email"),
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "email": format!("x-{}@example.com", Uuid::new_v4()), "reason": "nope" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            &format!("/api/v1/admin/access/{new_oc_id}/revoke"),
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "reason": "nope" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/access/{new_oc_id}"),
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "role": "PARTICIPANT", "reason": "nope" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // OC adds a SPONSOR under the valid sponsor organization (201).
    let sponsor_email = format!("sponsor-rep-{}@example.com", Uuid::new_v4());
    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access",
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "email": &sponsor_email, "role": "SPONSOR", "sponsorId": sponsor_id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let sp_json = common::parse_json(&body);
    let sp_access_id = Uuid::parse_str(sp_json["id"].as_str().unwrap()).unwrap();
    created_access_ids.push(sp_access_id);
    assert_eq!(sp_json["sponsorId"], sponsor_id.to_string());
    assert_eq!(sp_json["createdBy"], oc_fx.user.id.to_string());

    // Unbound email edit succeeds (200) and updates updatedBy.
    let corrected_email = format!("sponsor-fixed-{}@example.com", Uuid::new_v4());
    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/access/{sp_access_id}/email"),
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "email": &corrected_email, "reason": "Typo fix" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let fixed_json = common::parse_json(&body);
    assert_eq!(fixed_json["email"], corrected_email);
    assert_eq!(fixed_json["updatedBy"], oc_fx.user.id.to_string());

    // Bound entry email edit is rejected (409).
    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/access/{}/email", part_fx.allowlist.id),
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "email": format!("newp-{}@example.com", Uuid::new_v4()), "reason": "nope" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Revoking logged-in participant immediately invalidates their session.
    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            &format!("/api/v1/admin/access/{}/revoke", part_fx.allowlist.id),
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "reason": "Withdrew" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, _) = common::send(
        prod_app.clone(),
        req_with_cookie("GET", "/api/v1/auth/me", &part_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Restoring clears revokedAt, but previously revoked session stays dead.
    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            &format!("/api/v1/admin/access/{}/restore", part_fx.allowlist.id),
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "reason": "Re-admitted" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(common::parse_json(&body)["revokedAt"].is_null());

    let (status, _, _) = common::send(
        prod_app.clone(),
        req_with_cookie("GET", "/api/v1/auth/me", &part_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // ADMIN changes participant -> SPONSOR (linking sponsorId) and revokes sessions.
    let (new_tok, _) = part_fx.add_session(&db).await;
    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/access/{}", part_fx.allowlist.id),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "role": "SPONSOR", "sponsorId": sponsor_id, "reason": "Moved to sponsor" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(common::parse_json(&body)["role"], "SPONSOR");
    let (status, _, _) = common::send(
        prod_app.clone(),
        req_with_cookie("GET", "/api/v1/auth/me", &new_tok),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Bulk import: dryRun does not write; live commit classifies every outcome.
    let fresh_email = format!("bulk-fresh-{}@example.com", Uuid::new_v4());
    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access/import",
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({
                "dryRun": true,
                "emails": [&fresh_email, "not-an-email", &fresh_email, &corrected_email, &admin_fx.user.email]
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let dry = common::parse_json(&body);
    assert_eq!(dry["dryRun"], true);
    assert_eq!(dry["counts"]["created"], 1);
    assert_eq!(dry["counts"]["invalidEmail"], 1);
    assert_eq!(dry["counts"]["duplicateInput"], 1);
    assert_eq!(dry["counts"]["roleConflict"], 2);
    assert!(
        allowlist::Entity::find()
            .filter(allowlist::Column::Email.eq(&fresh_email))
            .one(&db)
            .await
            .unwrap()
            .is_none()
    );

    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access/import",
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({
                "dryRun": false,
                "emails": [&fresh_email]
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(common::parse_json(&body)["counts"]["created"], 1);
    let imported_row = allowlist::Entity::find()
        .filter(allowlist::Column::Email.eq(&fresh_email))
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    created_access_ids.push(imported_row.id);

    // Bulk import empty batch is rejected (422).
    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access/import",
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "dryRun": true, "emails": [] }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Access search q == 200 chars is accepted; q > 200 chars returns 422 scoped to `q`.
    let exact_q = "b".repeat(200);
    let (status, _, _) = common::send(
        prod_app.clone(),
        req_with_cookie(
            "GET",
            &format!("/api/v1/admin/access?q={exact_q}"),
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let long_q = "b".repeat(201);
    let (status, _, body) = common::send(
        prod_app.clone(),
        req_with_cookie(
            "GET",
            &format!("/api/v1/admin/access?q={long_q}"),
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        common::parse_json(&body)["error"]["fields"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["path"] == "q")
    );

    // Pagination bounds (limit=101, limit=0, page=0) return 422 scoped to the offending field.
    for (query, field) in [
        ("limit=101", "limit"),
        ("limit=0", "limit"),
        ("page=0", "page"),
    ] {
        let (status, _, body) = common::send(
            prod_app.clone(),
            req_with_cookie(
                "GET",
                &format!("/api/v1/admin/access?{query}"),
                &oc_fx.session_token,
            ),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "query={query}");
        assert!(
            common::parse_json(&body)["error"]["fields"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["path"] == field),
            "query={query}, body={body}"
        );
    }

    // Unknown, duplicate, and overflowing query params return 400 with fail-closed prod redaction.
    let dev_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Development),
    ));
    for query in ["foo=bar", "q=a&q=b", "page=99999999999999999999999999"] {
        let (status, _, body) = common::send(
            prod_app.clone(),
            req_with_cookie(
                "GET",
                &format!("/api/v1/admin/access?{query}"),
                &oc_fx.session_token,
            ),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "prod query={query}");
        assert_eq!(
            common::parse_json(&body)["error"]["message"],
            "Invalid request payload"
        );
    }
    let (status, _, dev_body) = common::send(
        dev_app,
        req_with_cookie(
            "GET",
            "/api/v1/admin/access?page=99999999999999999999999999",
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_ne!(
        common::parse_json(&dev_body)["error"]["message"],
        "Invalid request payload"
    );

    // Single create and unbound email update reject email > 254 chars (422).
    let long_email = format!("{}@example.com", "a".repeat(250));
    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access",
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "email": &long_email, "role": "PARTICIPANT" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _, _) = common::send(
        prod_app.clone(),
        json_req(
            "PATCH",
            &format!("/api/v1/admin/access/{sp_access_id}/email"),
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "email": &long_email, "reason": "Too long" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Bulk import flags oversized ASCII and expanding multi-byte UTF-8 ('İ' -> "i\u{0307}")
    // emails as INVALID_EMAIL and truncates echoed strings safely to 254 chars.
    let multibyte_over = "İ".repeat(300);
    let multibyte_expand = "İ".repeat(200);
    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access/import",
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "dryRun": true, "emails": [&long_email, &multibyte_over, &multibyte_expand] }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let trunc_json = common::parse_json(&body);
    assert_eq!(trunc_json["counts"]["invalidEmail"], 3);
    for idx in 0..3 {
        assert_eq!(trunc_json["results"][idx]["outcome"], "INVALID_EMAIL");
        assert_eq!(
            trunc_json["results"][idx]["email"]
                .as_str()
                .unwrap()
                .chars()
                .count(),
            254
        );
    }

    // Live import classifies alreadyActive cleanly.
    let (status, _, body) = common::send(
        prod_app.clone(),
        json_req(
            "POST",
            "/api/v1/admin/access/import",
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({
                "dryRun": false,
                "emails": [&fresh_email]
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(common::parse_json(&body)["counts"]["alreadyActive"], 1);

    // Revoking OC actor fails closed even with an unrevoked session cookie.
    let mut oc_entry: allowlist::ActiveModel = oc_fx.allowlist.clone().into();
    oc_entry.revoked_at = Set(Some(chrono::Utc::now().fixed_offset()));
    allowlist::Entity::update(oc_entry).exec(&db).await.unwrap();
    let (status, _, _) = common::send(
        prod_app,
        json_req(
            "POST",
            "/api/v1/admin/access",
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            json!({ "email": format!("after-revoke-{}@example.com", Uuid::new_v4()), "role": "PARTICIPANT" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    cleanup_allowlist_and_audits(&db, &created_access_ids).await;
    part_fx.cleanup(&db).await;
    cleanup_sponsors_and_audits(&db, &created_sponsor_ids).await;
    oc_fx.cleanup(&db).await;
    admin_fx.cleanup(&db).await;
}
