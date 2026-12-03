//! A Laravel Rust package to customize, remove or rename the `meta` and `links` of your
//! paginated API resource responses, and to convert resource keys to camel case.
//!
//! This is the Rust port of the [`toneflix/laravel-resource-modifier`](https://github.com/toneflix/laravel-resource-modifier)
//! PHP package. Register [`ResourceModifierServiceProvider`] in your application, implement
//! [`JsonResource`] for your resources, then respond with them:
//!
//! ```ignore
//! use resource_modifier::JsonResource;
//!
//! pub async fn index() -> laravel::Result<Json<Value>> {
//!     let users = User::query().order_by(User::id).paginate(15).await?;
//!
//!     Ok(UserResource::collection(users.map(UserResource)).response())
//! }
//! ```

mod collection;
mod command;
mod config;
mod provider;
mod resource;

pub use collection::{
    AnonymousCollection, CollectsResources, ResourceCollection, Resources, pagination_information,
};
pub use command::ResourceMakeCommand;
pub use config::{PaginatedResponseExtra, ResourceModifierConfig};
pub use provider::ResourceModifierServiceProvider;
pub use resource::{JsonResource, camel_keys};
