//! Сканирование, загрузка и изоляция сторонних плагинов CLAP/VST3.

pub mod clap_host;
pub mod sandbox;
pub mod scanner;
pub mod vst3_host;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginFormat {
    Clap,
    Vst3,
}

#[derive(Debug, Clone)]
pub struct PluginDescriptor {
    pub id: String,
    pub name: String,
    pub format: PluginFormat,
}
