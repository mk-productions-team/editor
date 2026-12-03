pub mod prelude {
    pub use crate::configuration::ConfigurationPlugin;
    pub use crate::explorer::ExplorerPlugin;
    pub use crate::properties::PropertiesPlugin;
    pub use crate::tools::ToolsPlugin;
}
mod configuration;
mod explorer;
mod properties;
mod tools;
