use laravel::foundation::ApplicationBuilder;
use laravel::http::Json;
use laravel::pagination::{self, Paginator};
use laravel::testing::prelude::*;
use resource_modifier::{
    CollectsResources, JsonResource, PaginatedResponseExtra, ResourceModifierConfig,
    ResourceModifierServiceProvider, Resources,
};
use serde::Serialize;
use serde_json::{Map, Value, json};

#[derive(Clone, Serialize)]
struct User {
    id: u64,
    name: String,
    email: String,
}

struct UserResource(User);

impl JsonResource for UserResource {
    fn to_array(&self) -> Value {
        json!({
            "id": self.0.id,
            "name": self.0.name,
            "email": self.0.email,
            "name_email": format!("{} {}", self.0.name, self.0.email),
        })
    }
}

struct UserCollection;

impl CollectsResources for UserCollection {
    fn to_array(&self, resources: Vec<Value>) -> Vec<Value> {
        resources.into_iter().rev().collect()
    }

    fn pagination_information(
        &self,
        paginated: &Map<String, Value>,
        mut default: Map<String, Value>,
    ) -> Map<String, Value> {
        default.insert("page".into(), paginated["current_page"].clone());

        default
    }
}

fn users(count: u64) -> Vec<User> {
    (1..=count)
        .map(|id| User {
            id,
            name: format!("User {id}"),
            email: format!("user{id}@example.com"),
        })
        .collect()
}

fn page() -> Paginator<UserResource> {
    let all = users(10);
    let current = pagination::current_page();
    let items = all
        .into_iter()
        .skip(((current - 1) * 6) as usize)
        .take(6)
        .map(UserResource)
        .collect();

    Paginator::new(items, 10, 6, current)
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(ResourceModifierServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.get("/user", async || -> Json<Value> {
                    UserResource(users(1).remove(0)).response()
                });
                route.get("/users", async || -> Json<Value> {
                    UserResource::collection(page()).response()
                });
                route.get("/all-users", async || -> Json<Value> {
                    UserResource::collection(
                        users(10).into_iter().map(UserResource).collect::<Vec<_>>(),
                    )
                    .response()
                });
                route.get("/custom-users", async || -> Json<Value> {
                    UserCollection.make(page()).response()
                });
            });
        })
}

fn create() -> Application {
    configure().create()
}

fn with(update: impl FnOnce(&mut ResourceModifierConfig) + Send + 'static) -> Application {
    configure()
        .with_config(|config, _| update(config.section_mut::<ResourceModifierConfig>()))
        .create()
}

#[laravel::test(app = create)]
async fn the_provider_registers_the_default_config(_app: Application) {
    let config = laravel::config()
        .section::<ResourceModifierConfig>()
        .clone();

    assert_eq!(config, ResourceModifierConfig::default());
    assert_eq!(
        config.paginated_response_extra,
        PaginatedResponseExtra::both()
    );
    assert!(!config.prefer_camel_casing);
}

#[laravel::test(app = create)]
async fn a_resource_is_wrapped_in_data(app: Application) {
    app.get("/api/user").await.assert_ok().assert_json(json!({
        "data": { "id": 1, "name_email": "User 1 user1@example.com" }
    }));
}

#[laravel::test]
async fn can_convert_resource_to_camel_case() {
    let app = with(|config| config.prefer_camel_casing = true);
    let json = app.get("/api/user").await.assert_ok().json();

    assert_eq!(json["data"]["nameEmail"], "User 1 user1@example.com");
    assert!(json["data"].get("name_email").is_none());
}

#[laravel::test(app = create)]
async fn can_load_collection(app: Application) {
    let json = app.get("/api/users").await.assert_ok().json();

    assert_eq!(json["data"].as_array().unwrap().len(), 6);
    assert_eq!(
        json["links"],
        json!({
            "first": "http://localhost/api/users?page=1",
            "last": "http://localhost/api/users?page=2",
            "prev": null,
            "next": "http://localhost/api/users?page=2",
        })
    );

    let meta = json["meta"].as_object().unwrap();
    let keys: Vec<&str> = meta.keys().map(String::as_str).collect();

    assert_eq!(
        keys,
        [
            "to",
            "from",
            "links",
            "path",
            "total",
            "per_page",
            "last_page",
            "current_page"
        ]
    );
    assert_eq!(meta["total"], 10);
    assert_eq!(meta["current_page"], 1);
    assert_eq!(meta["to"], 6);
}

#[laravel::test]
async fn can_load_collection_with_meta_as_configured() {
    let app = with(|config| {
        config.paginated_response_meta = [
            ("per_page", "perPage"),
            ("last_page", "lastPage"),
            ("current_page", "currentPage"),
        ]
        .map(|(field, key)| (field.to_owned(), key.to_owned()))
        .to_vec();
        config.paginated_response_links = Vec::new();
    });
    let json = app.get("/api/users").await.assert_ok().json();

    assert_eq!(
        json["meta"],
        json!({ "perPage": 6, "lastPage": 2, "currentPage": 1 })
    );
    assert_eq!(json["links"], json!({}));
}

#[laravel::test]
async fn can_load_collection_with_links_as_configured() {
    let app = with(|config| {
        config.paginated_response_links = [
            ("first", "firstItem"),
            ("last", "lastItem"),
            ("prev", "previousItem"),
            ("next", "nextItem"),
        ]
        .map(|(field, key)| (field.to_owned(), key.to_owned()))
        .to_vec();
        config.paginated_response_meta = Vec::new();
    });
    let json = app.get("/api/users?page=2").await.assert_ok().json();

    assert_eq!(
        json["links"]["firstItem"],
        "http://localhost/api/users?page=1"
    );
    assert_eq!(
        json["links"]["previousItem"],
        "http://localhost/api/users?page=1"
    );
    assert_eq!(json["links"]["nextItem"], Value::Null);
    assert_eq!(json["data"].as_array().unwrap().len(), 4);
}

#[laravel::test]
async fn can_load_collection_without_links_as_configured() {
    let app = with(|config| config.paginated_response_extra.links = None);
    let json = app.get("/api/users").await.assert_ok().json();

    assert!(json.get("links").is_none());
    assert!(json.get("meta").is_some());
}

#[laravel::test]
async fn can_load_collection_without_meta_as_configured() {
    let app = with(|config| config.paginated_response_extra.meta = None);
    let json = app.get("/api/users").await.assert_ok().json();

    assert!(json.get("meta").is_none());
    assert!(json.get("links").is_some());
}

#[laravel::test]
async fn can_load_collection_without_meta_and_links_as_configured() {
    let app = with(|config| config.paginated_response_extra = PaginatedResponseExtra::none());
    let json = app.get("/api/users").await.assert_ok().json();

    assert_eq!(
        json.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["data"]
    );
}

#[laravel::test]
async fn can_rename_the_meta_and_links_blocks() {
    let app = with(|config| {
        config.paginated_response_extra = PaginatedResponseExtra {
            meta: Some("metadata".into()),
            links: Some("linkdata".into()),
        };
    });
    let json = app.get("/api/users").await.assert_ok().json();

    assert_eq!(json["metadata"]["total"], 10);
    assert_eq!(
        json["linkdata"]["last"],
        "http://localhost/api/users?page=2"
    );
    assert!(json.get("meta").is_none());
}

#[laravel::test]
async fn can_convert_paginated_collection_and_meta_to_camel_case() {
    let app = with(|config| config.prefer_camel_casing = true);
    let json = app.get("/api/users").await.assert_ok().json();

    assert!(json["data"][0].get("nameEmail").is_some());
    assert_eq!(json["meta"]["perPage"], 6);
    assert_eq!(json["meta"]["currentPage"], 1);
}

#[laravel::test]
async fn can_convert_none_paginated_collection_resource_to_camel_case() {
    let app = with(|config| config.prefer_camel_casing = true);
    let json = app.get("/api/all-users").await.assert_ok().json();

    assert_eq!(json["data"].as_array().unwrap().len(), 10);
    assert!(json["data"][0].get("nameEmail").is_some());
    assert!(json.get("meta").is_none());
}

#[laravel::test(app = create)]
async fn a_collection_of_your_own_can_change_data_and_pagination(app: Application) {
    let json = app.get("/api/custom-users").await.assert_ok().json();

    assert_eq!(json["data"][0]["id"], 6);
    assert_eq!(json["page"], 1);
    assert_eq!(json["meta"]["total"], 10);
}

#[test]
fn a_serialized_page_gets_the_configured_information() {
    let page = Paginator::new(
        vec![UserResource(users(1).remove(0)).resolve_with(&ResourceModifierConfig::default())],
        1,
        15,
        1,
    );
    let response = UserResource::collection(Resources::page(page))
        .to_response_with(&ResourceModifierConfig::default());

    assert_eq!(
        response["data"][0]["name_email"],
        "User 1 user1@example.com"
    );
    assert_eq!(response["meta"]["total"], 1);
    assert_eq!(response["links"]["next"], Value::Null);
}
