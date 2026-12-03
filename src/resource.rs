use laravel::http::Json;
use laravel::str::Str;
use serde_json::{Map, Value, json};

use crate::{ResourceCollection, ResourceModifierConfig, Resources};

/// A single API resource, the counterpart of the PHP package's `JsonResource`.
///
/// Implement [`to_array`](JsonResource::to_array) to shape the resource, then respond with
/// [`response`](JsonResource::response), which wraps it under `data`:
///
/// ```ignore
/// use resource_modifier::JsonResource;
/// use serde_json::{Value, json};
///
/// pub struct UserResource(pub User);
///
/// impl JsonResource for UserResource {
///     fn to_array(&self) -> Value {
///         json!({ "id": self.0.id, "name_email": format!("{} {}", self.0.name, self.0.email) })
///     }
/// }
///
/// pub async fn show(user: User) -> Json<Value> {
///     UserResource(user).response()
/// }
/// ```
pub trait JsonResource {
    /// Transform the resource into its JSON shape.
    fn to_array(&self) -> Value;

    /// The resource's JSON shape after the configured key casing is applied.
    fn resolve(&self) -> Value {
        self.resolve_with(&ResourceModifierConfig::current())
    }

    /// [`resolve`](JsonResource::resolve) with the given configuration.
    fn resolve_with(&self, config: &ResourceModifierConfig) -> Value {
        let data = self.to_array();

        if config.prefer_camel_casing {
            return camel_keys(data);
        }

        data
    }

    /// The response body, with the resolved resource under `data`.
    fn to_response(&self) -> Value {
        json!({ "data": self.resolve() })
    }

    /// The JSON response for the resource.
    fn response(&self) -> Json<Value> {
        Json(self.to_response())
    }

    /// An anonymous collection of resources, from a list or a paginator.
    fn collection(resources: impl Into<Resources<Self>>) -> ResourceCollection<Self>
    where
        Self: Sized,
    {
        ResourceCollection::new(resources)
    }
}

/// Convert the top level keys of an object to camel case, leaving any other value as it is.
pub fn camel_keys(value: Value) -> Value {
    let Value::Object(object) = value else {
        return value;
    };

    Value::Object(
        object
            .into_iter()
            .map(|(key, value)| (key.camel(), value))
            .collect::<Map<_, _>>(),
    )
}
