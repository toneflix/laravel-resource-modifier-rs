/// Which pagination blocks a paginated collection response carries, and the key of each.
///
/// `None` drops the block. The default keeps both under `meta` and `links`, like the PHP
/// package's `['meta', 'links']`. A renamed key, such as `Some("metadata".into())`, matches the
/// PHP package's mapped form, `['meta' => 'metadata']`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaginatedResponseExtra {
    /// The key of the `meta` block.
    pub meta: Option<String>,
    /// The key of the `links` block.
    pub links: Option<String>,
}

impl PaginatedResponseExtra {
    /// Keep both blocks under their default keys.
    pub fn both() -> Self {
        Self {
            meta: Some("meta".into()),
            links: Some("links".into()),
        }
    }

    /// Drop both blocks.
    pub fn none() -> Self {
        Self {
            meta: None,
            links: None,
        }
    }
}

impl Default for PaginatedResponseExtra {
    fn default() -> Self {
        Self::both()
    }
}

/// The package configuration, the counterpart of the PHP package's `config/resource-modifier.php`.
///
/// Override it in your application's `with_config` callback:
///
/// ```ignore
/// config.section_mut::<resource_modifier::ResourceModifierConfig>().prefer_camel_casing = true;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceModifierConfig {
    /// The pagination blocks added to paginated collection responses.
    pub paginated_response_extra: PaginatedResponseExtra,
    /// The paginator fields listed in `meta`, as `(field, key)` pairs in output order.
    ///
    /// Supported fields: `to`, `from`, `links`, `path`, `total`, `per_page`, `last_page`,
    /// `current_page`. A field the paginator lacks is `null`.
    pub paginated_response_meta: Vec<(String, String)>,
    /// The page URLs listed in `links`, as `(field, key)` pairs in output order.
    ///
    /// Supported fields: `first`, `last`, `prev`, `next`.
    pub paginated_response_links: Vec<(String, String)>,
    /// Convert the top level keys of every resource, and the `meta` keys, to camel case.
    pub prefer_camel_casing: bool,
}

impl Default for ResourceModifierConfig {
    fn default() -> Self {
        let same = |fields: &[&str]| {
            fields
                .iter()
                .map(|field| ((*field).to_owned(), (*field).to_owned()))
                .collect()
        };

        Self {
            paginated_response_extra: PaginatedResponseExtra::default(),
            paginated_response_meta: same(&[
                "to",
                "from",
                "links",
                "path",
                "total",
                "per_page",
                "last_page",
                "current_page",
            ]),
            paginated_response_links: same(&["first", "last", "prev", "next"]),
            prefer_camel_casing: false,
        }
    }
}

impl ResourceModifierConfig {
    /// The application's configuration, or the defaults when the service provider isn't
    /// registered.
    ///
    /// # Panics
    ///
    /// Panics when called outside the application's context.
    pub fn current() -> Self {
        laravel::config().get::<Self>().cloned().unwrap_or_default()
    }
}
