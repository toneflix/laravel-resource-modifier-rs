use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::ResourceModifierConfig;
use crate::command::ResourceMakeCommand;

/// Registers [`ResourceModifierConfig`] and the `mod:resource` command.
pub struct ResourceModifierServiceProvider;

impl ServiceProvider for ResourceModifierServiceProvider {
    fn config(&self, config: &mut Config, _env: &Env) {
        config.set(ResourceModifierConfig::default());
    }

    fn register(&self, app: &mut Registrar) {
        app.commands().add::<ResourceMakeCommand>();
    }
}
