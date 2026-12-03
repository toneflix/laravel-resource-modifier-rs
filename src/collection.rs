use laravel::http::Json;
use laravel::pagination::{Paginator, SimplePaginator};
use laravel::str::Str;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::{JsonResource, ResourceModifierConfig};

/// The resources a collection holds: a plain list or one page of a paginator.
pub enum Resources<R> {
    /// A list of resources, sent without pagination information.
    List(Vec<R>),
    /// A page from `paginate`.
    Paginator(Paginator<R>),
    /// A page from `simple_paginate`.
    Simple(SimplePaginator<R>),
    /// Any other serialized paginator, such as one from `cursor_paginate`, whose items are
    /// already resolved. Build it with [`Resources::page`].
    Page(Map<String, Value>),
}

impl<R> Resources<R> {
    /// A page from any serializable paginator whose items are resolved resources, such as
    /// `cursor_page.map(|user| UserResource(user).resolve())`.
    pub fn page(paginator: impl Serialize) -> Self {
        Self::Page(to_object(paginator))
    }
}

impl<R> From<Vec<R>> for Resources<R> {
    fn from(resources: Vec<R>) -> Self {
        Self::List(resources)
    }
}

impl<R> From<Paginator<R>> for Resources<R> {
    fn from(resources: Paginator<R>) -> Self {
        Self::Paginator(resources)
    }
}

impl<R> From<SimplePaginator<R>> for Resources<R> {
    fn from(resources: SimplePaginator<R>) -> Self {
        Self::Simple(resources)
    }
}

/// A resource collection of your own, the counterpart of extending the PHP package's
/// `ResourceCollection`.
///
/// Both hooks are optional:
///
/// ```ignore
/// use resource_modifier::CollectsResources;
///
/// pub struct UserCollection;
///
/// impl CollectsResources for UserCollection {}
///
/// pub async fn index() -> laravel::Result<Json<Value>> {
///     let users = User::query().order_by(User::id).paginate(15).await?;
///
///     Ok(UserCollection.make(users.map(UserResource)).response())
/// }
/// ```
pub trait CollectsResources {
    /// Transform the resolved resources before they're sent under `data`.
    fn to_array(&self, resources: Vec<Value>) -> Vec<Value> {
        resources
    }

    /// Replace the pagination information of a paginated response. `paginated` is the
    /// serialized paginator and `default` the information built from the configuration.
    fn pagination_information(
        &self,
        paginated: &Map<String, Value>,
        default: Map<String, Value>,
    ) -> Map<String, Value> {
        let _ = paginated;

        default
    }

    /// A collection of `resources` that uses these hooks.
    fn make<R: JsonResource>(
        self,
        resources: impl Into<Resources<R>>,
    ) -> ResourceCollection<R, Self>
    where
        Self: Sized,
    {
        ResourceCollection::using(self, resources)
    }
}

/// The collection used by [`JsonResource::collection`], with the default hooks.
pub struct AnonymousCollection;

impl CollectsResources for AnonymousCollection {}

/// A collection of resources, sent under `data` with the configured pagination information.
pub struct ResourceCollection<R, C = AnonymousCollection> {
    resources: Resources<R>,
    collection: C,
}

impl<R: JsonResource> ResourceCollection<R> {
    /// An anonymous collection of `resources`.
    pub fn new(resources: impl Into<Resources<R>>) -> Self {
        Self::using(AnonymousCollection, resources)
    }
}

impl<R: JsonResource, C: CollectsResources> ResourceCollection<R, C> {
    /// A collection of `resources` that uses the hooks of `collection`.
    pub fn using(collection: C, resources: impl Into<Resources<R>>) -> Self {
        Self {
            resources: resources.into(),
            collection,
        }
    }

    /// The response body, built with the application's configuration.
    pub fn to_response(self) -> Value {
        self.to_response_with(&ResourceModifierConfig::current())
    }

    /// The response body, built with the given configuration.
    pub fn to_response_with(self, config: &ResourceModifierConfig) -> Value {
        let resolve = |resource: R| resource.resolve_with(config);

        let paginated = match self.resources {
            Resources::List(resources) => {
                let data = self
                    .collection
                    .to_array(resources.into_iter().map(resolve).collect());

                return json!({ "data": data });
            }
            Resources::Paginator(page) => to_object(page.map(resolve)),
            Resources::Simple(page) => to_object(page.map(resolve)),
            Resources::Page(page) => page,
        };

        let data = match paginated.get("data") {
            Some(Value::Array(items)) => items.clone(),
            _ => Vec::new(),
        };

        let information = self
            .collection
            .pagination_information(&paginated, pagination_information(&paginated, config));

        let mut response = Map::new();
        response.insert("data".into(), Value::Array(self.collection.to_array(data)));
        response.extend(information);

        Value::Object(response)
    }

    /// The JSON response for the collection.
    pub fn response(self) -> Json<Value> {
        Json(self.to_response())
    }
}

/// The `links` and `meta` blocks of a serialized paginator, as the configuration lays them out.
pub fn pagination_information(
    paginated: &Map<String, Value>,
    config: &ResourceModifierConfig,
) -> Map<String, Value> {
    let mut information = Map::new();
    let extra = &config.paginated_response_extra;

    if let Some(key) = &extra.links {
        let links = config
            .paginated_response_links
            .iter()
            .map(|(field, name)| {
                let value = paginated
                    .get(&format!("{field}_page_url"))
                    .cloned()
                    .unwrap_or(Value::Null);

                (name.clone(), value)
            })
            .collect();

        information.insert(key.clone(), Value::Object(links));
    }

    if let Some(key) = &extra.meta {
        const EXCLUDED: [&str; 5] = [
            "data",
            "first_page_url",
            "last_page_url",
            "prev_page_url",
            "next_page_url",
        ];

        let meta = config
            .paginated_response_meta
            .iter()
            .map(|(field, name)| {
                let name = if config.prefer_camel_casing {
                    name.camel()
                } else {
                    name.clone()
                };
                let value = match EXCLUDED.contains(&field.as_str()) {
                    true => Value::Null,
                    false => paginated.get(field).cloned().unwrap_or(Value::Null),
                };

                (name, value)
            })
            .collect();

        information.insert(key.clone(), Value::Object(meta));
    }

    information
}

fn to_object(page: impl Serialize) -> Map<String, Value> {
    match serde_json::to_value(page) {
        Ok(Value::Object(object)) => object,
        _ => Map::new(),
    }
}
