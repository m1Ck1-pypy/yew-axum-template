use std::env;

#[derive(Debug)]
pub struct Config {
    // pub database_url: String,
    pub server_port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            // database_url: "".to_string(),
            server_port: 3000,
        }
    }
}

impl Config {
    pub fn new() -> Self {
        // let database_url = get_database_url();
        let server_port = get_server_port();

        Self {
            // database_url,
            server_port,
        }
    }
}

fn get_server_port() -> u16 {
    env::var("SERVER_PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .unwrap_or(3000)
}
