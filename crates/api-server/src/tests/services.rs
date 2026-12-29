use super::*;

#[tokio::test]
async fn health_endpoint_responds_ok() {
    let response = send(&test_app(), Method::GET, "/health").await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn register_then_list_services() {
    let app = test_app();
    register_sample(&app, &sample("svc-1")).await;

    let response = send(&app, Method::GET, "/api/services").await;
    assert_eq!(response.status(), StatusCode::OK);

    let page: Page<ServiceItem> = decode(response).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].id, "svc-1");
    assert_eq!(page.limit, shared_types::DEFAULT_PAGE_LIMIT);
}

#[tokio::test]
async fn upserts_services_with_rest_semantics() {
    let app = test_app();
    let item = sample("svc-1");

    let response = send_json(&app, Method::POST, "/api/services", &item).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(
        response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok()),
        Some("/api/services/svc-1")
    );

    let response = send(&app, Method::GET, "/api/services/svc-1").await;
    assert_eq!(response.status(), StatusCode::OK);
    let fetched: ServiceItem = decode(response).await;
    assert_eq!(fetched, item);

    let mut updated = item.clone();
    updated.name = "Auth v2".into();
    let response = send_json(&app, Method::POST, "/api/services", &updated).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().get(header::LOCATION).is_none());
}

#[tokio::test]
async fn rejects_invalid_service_with_bad_request() {
    let mut item = sample("svc-1");
    item.id.clear();

    let response = send_json(&test_app(), Method::POST, "/api/services", &item).await;
    assert_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
}

#[tokio::test]
async fn filters_services_by_category() {
    let app = test_app();
    for (id, category) in [("svc-1", "Security"), ("svc-2", "Finance")] {
        let mut item = sample(id);
        item.category = category.into();
        register_sample(&app, &item).await;
    }

    let response = send(&app, Method::GET, "/api/services?category=Finance").await;
    let page: Page<ServiceItem> = decode(response).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, "svc-2");
}

#[tokio::test]
async fn paginates_services() {
    let app = test_app();
    for index in 0..3 {
        register_sample(&app, &sample(&format!("svc-{index}"))).await;
    }

    let response = send(&app, Method::GET, "/api/services?limit=2&offset=2").await;
    let page: Page<ServiceItem> = decode(response).await;
    assert_eq!(page.total, 3);
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.limit, 2);
    assert_eq!(page.offset, 2);
}

#[tokio::test]
async fn rejects_invalid_pagination() {
    let app = test_app();
    let response = send(&app, Method::GET, "/api/services?limit=0").await;
    assert_error(response, StatusCode::BAD_REQUEST, "validation_error").await;

    let response = send(&app, Method::GET, "/api/services?limit=1000").await;
    assert_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
}

#[tokio::test]
async fn malformed_queries_and_bodies_use_the_error_envelope() {
    let app = test_app();

    let response = send(&app, Method::GET, "/api/services?limit=abc").await;
    assert_error(response, StatusCode::BAD_REQUEST, "invalid_query").await;

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/services")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{bad"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_error(response, StatusCode::BAD_REQUEST, "invalid_json").await;

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/services")
                .body(Body::from("{}"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_error(
        response,
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "unsupported_media_type",
    )
    .await;

    let response = send(&app, Method::GET, "/api/missing").await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;

    let response = send(&app, Method::DELETE, "/api/services").await;
    assert_error(
        response,
        StatusCode::METHOD_NOT_ALLOWED,
        "method_not_allowed",
    )
    .await;
}

#[tokio::test]
async fn ticket_lifecycle_through_the_api() {
    let app = test_app();
    register_sample(&app, &sample("svc-1")).await;

    let request = CreateTicketRequest {
        service_id: "svc-1".into(),
        payload: "please investigate".into(),
    };
    let response = send_json(&app, Method::POST, "/api/tickets", &request).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let ticket: ServiceTicket = decode(response).await;
    assert_eq!(ticket.status, TicketStatus::Open);
    assert!(!ticket.ticket_id.is_empty());

    let response = send(
        &app,
        Method::GET,
        &format!("/api/tickets/{}", ticket.ticket_id),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let fetched: ServiceTicket = decode(response).await;
    assert_eq!(fetched, ticket);

    let response = send_json(
        &app,
        Method::PATCH,
        &format!("/api/tickets/{}", ticket.ticket_id),
        &UpdateTicketStatusRequest {
            status: TicketStatus::InProgress,
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let updated: ServiceTicket = decode(response).await;
    assert_eq!(updated.status, TicketStatus::InProgress);

    let response = send(
        &app,
        Method::GET,
        "/api/tickets?service_id=svc-1&status=in_progress",
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let page: Page<ServiceTicket> = decode(response).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].ticket_id, ticket.ticket_id);

    let response = send(&app, Method::GET, "/api/tickets?service_id=svc-2").await;
    let page: Page<ServiceTicket> = decode(response).await;
    assert_eq!(page.total, 0);
}

#[tokio::test]
async fn ticket_errors_map_to_http_statuses() {
    let app = test_app();

    let request = CreateTicketRequest {
        service_id: "missing".into(),
        payload: "hello".into(),
    };
    let response = send_json(&app, Method::POST, "/api/tickets", &request).await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;

    register_sample(&app, &sample("svc-1")).await;
    let request = CreateTicketRequest {
        service_id: "svc-1".into(),
        payload: "hello".into(),
    };
    let response = send_json(&app, Method::POST, "/api/tickets", &request).await;
    let ticket: ServiceTicket = decode(response).await;

    let response = send_json(
        &app,
        Method::PATCH,
        &format!("/api/tickets/{}", ticket.ticket_id),
        &UpdateTicketStatusRequest {
            status: TicketStatus::Resolved,
        },
    )
    .await;
    assert_error(response, StatusCode::CONFLICT, "conflict").await;

    let response = send(&app, Method::GET, "/api/tickets/missing").await;
    assert_error(response, StatusCode::NOT_FOUND, "not_found").await;

    let response = send(&app, Method::GET, "/api/tickets?status=bogus").await;
    assert_error(response, StatusCode::BAD_REQUEST, "invalid_ticket_status").await;
}

#[tokio::test]
async fn rejects_invalid_ticket_payload() {
    let app = test_app();
    register_sample(&app, &sample("svc-1")).await;

    let request = CreateTicketRequest {
        service_id: "svc-1".into(),
        payload: String::new(),
    };
    let response = send_json(&app, Method::POST, "/api/tickets", &request).await;
    assert_error(response, StatusCode::BAD_REQUEST, "validation_error").await;
}

#[tokio::test]
async fn services_list_cache_exposes_hit_and_miss_metrics() {
    let app = test_app();

    let response = send(&app, Method::GET, "/api/services?limit=10&offset=0").await;
    assert_eq!(response.status(), StatusCode::OK);
    let _: Page<ServiceItem> = decode(response).await;

    let response = send(&app, Method::GET, "/api/services?limit=10&offset=0").await;
    assert_eq!(response.status(), StatusCode::OK);
    let _: Page<ServiceItem> = decode(response).await;

    let response = send(&app, Method::GET, "/metrics").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(body.to_vec()).unwrap();
    assert!(text.contains("one_services_cache_misses_total 1"), "{text}");
    assert!(text.contains("one_services_cache_hits_total 1"), "{text}");
}

#[tokio::test]
async fn tickets_list_cache_exposes_hit_and_miss_metrics() {
    let app = test_app();

    let response = send(&app, Method::GET, "/api/tickets?limit=10&offset=0").await;
    assert_eq!(response.status(), StatusCode::OK);
    let _: Page<ServiceTicket> = decode(response).await;

    let response = send(&app, Method::GET, "/api/tickets?limit=10&offset=0").await;
    assert_eq!(response.status(), StatusCode::OK);
    let _: Page<ServiceTicket> = decode(response).await;

    let response = send(&app, Method::GET, "/metrics").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(body.to_vec()).unwrap();
    assert!(text.contains("one_tickets_cache_misses_total 1"), "{text}");
    assert!(text.contains("one_tickets_cache_hits_total 1"), "{text}");
}

#[tokio::test]
async fn resources_list_cache_exposes_hit_and_miss_metrics() {
    let app = test_app();

    let response = send(&app, Method::GET, "/api/resources?limit=10&offset=0").await;
    assert_eq!(response.status(), StatusCode::OK);
    let _: Page<GenericResource> = decode(response).await;

    let response = send(&app, Method::GET, "/api/resources?limit=10&offset=0").await;
    assert_eq!(response.status(), StatusCode::OK);
    let _: Page<GenericResource> = decode(response).await;

    let response = send(&app, Method::GET, "/metrics").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let text = String::from_utf8(body.to_vec()).unwrap();
    assert!(
        text.contains("one_resources_cache_misses_total 1"),
        "{text}"
    );
    assert!(text.contains("one_resources_cache_hits_total 1"), "{text}");
}

#[tokio::test]
async fn tickets_list_cache_invalidated_after_create() {
    let app = test_app();
    register_sample(&app, &sample("svc-1")).await;

    let response = send(
        &app,
        Method::GET,
        "/api/tickets?service_id=svc-1&limit=10&offset=0",
    )
    .await;
    let page: Page<ServiceTicket> = decode(response).await;
    assert_eq!(page.total, 0);

    let response = send_json(
        &app,
        Method::POST,
        "/api/tickets",
        &CreateTicketRequest {
            service_id: "svc-1".into(),
            payload: "hello".into(),
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let response = send(
        &app,
        Method::GET,
        "/api/tickets?service_id=svc-1&limit=10&offset=0",
    )
    .await;
    let page: Page<ServiceTicket> = decode(response).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].service_id, "svc-1");
}

#[tokio::test]
async fn resources_list_cache_invalidated_after_upsert() {
    let app = test_app();

    let response = send(
        &app,
        Method::GET,
        "/api/resources?kind=doc&limit=10&offset=0",
    )
    .await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 0);

    let response = send_json(
        &app,
        Method::POST,
        "/api/resources",
        &UpsertResourceRequest {
            id: "r1".into(),
            kind: "doc".into(),
            data: serde_json::json!({"k":"v"}),
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);

    let response = send(
        &app,
        Method::GET,
        "/api/resources?kind=doc&limit=10&offset=0",
    )
    .await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, "r1");
}

#[tokio::test]
async fn services_list_cache_invalidated_after_register() {
    let app = test_app();

    let response = send(&app, Method::GET, "/api/services?limit=10&offset=0").await;
    let page: Page<ServiceItem> = decode(response).await;
    assert_eq!(page.total, 0);

    register_sample(&app, &sample("svc-1")).await;

    let response = send(&app, Method::GET, "/api/services?limit=10&offset=0").await;
    let page: Page<ServiceItem> = decode(response).await;
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].id, "svc-1");
}

#[tokio::test]
async fn resources_list_cache_invalidated_after_delete() {
    let app = test_app();

    let response = send_json(
        &app,
        Method::POST,
        "/api/resources",
        &UpsertResourceRequest {
            id: "r1".into(),
            kind: "doc".into(),
            data: serde_json::json!({"k":"v"}),
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);

    let response = send(
        &app,
        Method::GET,
        "/api/resources?kind=doc&limit=10&offset=0",
    )
    .await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 1);

    let response = send(&app, Method::DELETE, "/api/resources/r1").await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = send(
        &app,
        Method::GET,
        "/api/resources?kind=doc&limit=10&offset=0",
    )
    .await;
    let page: Page<GenericResource> = decode(response).await;
    assert_eq!(page.total, 0);
}
