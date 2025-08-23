mod config_reader;

use std::process::exit;
use reqwest::blocking::Client;
use rusqlite::{Connection, OpenFlags, Result};
use std::thread::sleep;
use std::time;
use std::time::Duration;
use serde_json;
use serde_json::json;
use crate::config_reader::ConfigData;

const BEERS: &str = "birre";
const BEER_ML: u32= 500;
const PONG: &str = "beerpong";
const PONG_ML: u32= 2000;
const DRINKS: &str = "drinks";
const DRINK_ML: u32= 400;
const WINE: &str = "vino";
const BOTTLE_ML: u32= 800;
const GLASSES: &str = "amari";
const GLASS_ML: u32 = 300;

#[derive(Debug)]
struct DbData {
    beers: u32,
    drinks: u32,
    glasses: u32,
    bottles: u32,
    pongs: u32,
}

impl DbData {
    fn get_liters_sum(&self) -> u32 {
        ((self.beers * BEER_ML) +
        (self.drinks * DRINK_ML) +
        (self.glasses * GLASS_ML) +
        (self.bottles * BOTTLE_ML) +
        (self.pongs * PONG_ML)) / 1000
    }
}

fn main() -> Result<()> {
    let config = match config_reader::load_config("./config.toml"){
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error opening config.toml: {e}");
            exit(1);
        }
    };

    let db_conn= match Connection::open_with_flags(&config.database.database_path, OpenFlags::SQLITE_OPEN_READ_ONLY){
        Ok(t) => t,
        Err(e) => {
            eprintln!("Error opening database: {e}");
            exit(1);
        }
    };
    match db_conn.busy_timeout(Duration::from_millis(500)){
        Ok(_) => {},
        Err(e) => {
            eprintln!("Error setting db: {e}");
            exit(1);
        }
    };

    let client = Client::builder()
        .build()
        .expect("Error building client");

    println!("Setup done. Starting loop");

    let mut old_sum = 0;
    loop {
        let start = time::Instant::now();
        match get_liters_from_db(&db_conn, &config) {
            Ok(sum) => {
                if sum != old_sum {
                    println!("{} Sum: {}", get_now(), sum);
                    match do_post_to_server(sum, &client, &config){
                        Ok(_) => {
                            old_sum = sum;
                        },
                        Err(_) => {
                            eprintln!("Send to server failed. Retrying")
                        }
                    }
                }
            }
            Err(e) => println!("Error while reading: {}", e),
        }

        let elapsed_millis = start.elapsed().as_millis() as u64;
        let millis_to_wait = 3000u64.saturating_sub(elapsed_millis).max(1000);
        sleep(Duration::from_millis(millis_to_wait));
    }
}

fn do_post_to_server(sum: u32, client: &Client, config: &ConfigData) -> Result<()> {
    let json = json!({"value": sum});
    match client
        .post(&config.network.server_address)
        .header("X-Client-Code", &config.network.client_name)
        .json(&json)
        .send()
    {
        Ok(resp) if resp.status().is_success() => {
            println!("{} Send {sum} OK", get_now());
        }
        Ok(resp) => {
            println!("Server error: {:?}", resp.status());
        }
        Err(e) => {
            eprintln!("Network error: {e}")
        }
    }
    Ok(())
}

fn get_liters_from_db(db_conn: &Connection, config: &ConfigData) -> Result<u32> {
    let query: &str = &config.database.query;
    let mut statement = db_conn.prepare(query)?;
    let sum = statement.query_row([], |row| {
        let data = DbData {
            beers: row.get(BEERS).unwrap_or(0),
            glasses: row.get(GLASSES).unwrap_or(0),
            drinks: row.get(DRINKS).unwrap_or(0),
            pongs: row.get(PONG).unwrap_or(0),
            bottles: row.get(WINE).unwrap_or(0),
        };
        //println!("data: {:?}", data);

        let result = data.get_liters_sum();
        Ok(result)
    })?;

    Ok(sum)
}

fn get_now() -> String {
    chrono::Utc::now().time().format("%H:%M:%S").to_string()
}