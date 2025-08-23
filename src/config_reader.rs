use serde::Deserialize;
use toml;
use std::{fs, path::Path};


#[derive(Deserialize)]
pub struct NetworkConfig{
    pub server_address: String,
    pub client_name: String
}

#[derive(Deserialize)]
pub struct DatabaseConfig{
    pub database_path: String,
    pub query: String
}

#[derive(Deserialize)]
pub struct ConfigData {
    pub network: NetworkConfig,
    pub database: DatabaseConfig,
}

pub fn load_config<P: AsRef<Path>>(path: P) -> Result<ConfigData, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let config: ConfigData = toml::from_str(&content)?;

    Ok(config)
}