# Laravel Resource Modifier for Rust

A [Laravel Rust](https://laravel.com/rust) package that lets you customize, remove or rename the `meta` and `links` of your paginated API resource responses, and convert resource keys to camel case. It's the Rust port of [toneflix/laravel-resource-modifier](https://github.com/toneflix/laravel-resource-modifier).

## Features

- Remove `meta` and `links` from paginated responses, or rename them.
- Choose and rename the `meta` fields (`to`, `from`, `links`, `path`, `total`, `per_page`, `last_page`, `current_page`) and the `links` fields (`first`, `last`, `prev`, `next`).
- Convert resource keys to camel case.
- `laravel mod:resource` to generate resources and resource collections.

## Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.1

## Installation

```shell
cargo add laravel-resource-modifier
```

Register the provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(resource_modifier::ResourceModifierServiceProvider);
    })
```

## Configuration

Out of the box the package sends the same blocks Laravel does. Change them in `with_config`, the counterpart of publishing `config/resource-modifier.php`:

```rust
use resource_modifier::{PaginatedResponseExtra, ResourceModifierConfig};

.with_config(|config, _| {
    let modifier = config.section_mut::<ResourceModifierConfig>();

    // Keep only `meta`, renamed to `metadata`.
    modifier.paginated_response_extra = PaginatedResponseExtra {
        meta: Some("metadata".into()),
        links: None,
    };

    // List only these meta fields, under these keys.
    modifier.paginated_response_meta = vec![
        ("total".into(), "total".into()),
        ("current_page".into(), "page".into()),
    ];

    modifier.prefer_camel_casing = true;
})
```

| PHP config key | Rust field | Default |
| --- | --- | --- |
| `paginated_response_extra` | `paginated_response_extra` | both, as `meta` and `links` |
| `paginated_response_meta` | `paginated_response_meta` | every field, same key |
| `paginated_response_links` | `paginated_response_links` | every field, same key |
| `prefer_camel_casing` | `prefer_camel_casing` | `false` |

## Generating resources

```shell
laravel mod:resource UserResource
laravel mod:resource UserCollection
laravel mod:resource User --collection
```

The command writes `src/http/resources/<name>.rs` and declares it in `src/http/resources/mod.rs`. Declare `pub mod resources;` in `src/http/mod.rs` once. Pass `--force` to overwrite an existing file. To change the generated code, put your own `stubs/resource.stub` or `stubs/resource-collection.stub` in your application; `{{ class }}` is replaced with the name.

## Usage

Implement `JsonResource` to shape a resource, then respond with it. The resource goes under `data`:

```rust
use laravel::prelude::*;
use resource_modifier::JsonResource;
use serde_json::{Value, json};

pub struct UserResource(pub User);

impl JsonResource for UserResource {
    fn to_array(&self) -> Value {
        json!({
            "id": self.0.id,
            "name_email": format!("{} {}", self.0.name, self.0.email),
        })
    }
}

pub async fn show(user: User) -> Json<Value> {
    UserResource(user).response()
}

pub async fn index() -> laravel::Result<Json<Value>> {
    let users = User::query().order_by(User::id).paginate(15).await?;

    Ok(UserResource::collection(users.map(UserResource)).response())
}
```

A collection takes a `Vec`, a `Paginator` or a `SimplePaginator` of resources. A paginated collection carries the configured `links` and `meta`:

```json
{
    "data": [{ "id": 1, "name_email": "Taylor taylor@example.com" }],
    "links": { "first": "…?page=1", "last": "…?page=3", "prev": null, "next": "…?page=2" },
    "meta": { "to": 15, "from": 1, "links": [], "path": "…", "total": 45, "per_page": 15, "last_page": 3, "current_page": 1 }
}
```

To shape a collection yourself, the counterpart of extending the PHP `ResourceCollection`, implement `CollectsResources` and build the collection with `make`:

```rust
use resource_modifier::CollectsResources;
use serde_json::{Map, Value};

pub struct UserCollection;

impl CollectsResources for UserCollection {
    fn to_array(&self, resources: Vec<Value>) -> Vec<Value> {
        resources
    }

    fn pagination_information(&self, paginated: &Map<String, Value>, default: Map<String, Value>) -> Map<String, Value> {
        default
    }
}

UserCollection.make(users.map(UserResource)).response()
```

| PHP | Rust |
| --- | --- |
| `JsonResource::toArray($request)` | `JsonResource::to_array(&self)` |
| `new UserResource($user)` | `UserResource(user).response()` |
| `UserResource::collection($users)` | `UserResource::collection(users.map(UserResource))` |
| `new UserCollection($users)` | `UserCollection.make(users.map(UserResource))` |
| `paginationInformation($request, $paginated, $default)` | `CollectsResources::pagination_information(paginated, default)` |
| `php artisan mod:resource` | `laravel mod:resource` |
| `php artisan vendor:publish --tag="resource-modifier"` | `with_config` |

### Differences from the PHP package

- Resources are a trait you implement, not a class you extend, and `to_array` takes no request. Inject what you need into the handler instead.
- A resource response is always `200 OK`. Laravel sends `201` for a model created in the same request; wrap the body in `Created(resource.to_response())` for that.
- `mod:resource` writes a Rust module under `src/http/resources` and fails when the file already exists. The PHP command printed an error and exited with `0`.
- A `CursorPaginator` needs its items resolved first: `UserResource::collection(Resources::page(page.map(|user| UserResource(user).resolve())))`.
- An empty `paginated_response_links` or `paginated_response_meta` sends `{}`. The PHP package sent `[]`.
- Configuration is set in code with `with_config`; there's no file to publish.
- Conditional attributes (`when`, `mergeWhen`, `MissingValue`) don't exist; build the JSON you want in `to_array`.

## Testing

```shell
cargo test
```

## License

MIT. See [LICENSE.md](LICENSE.md).
