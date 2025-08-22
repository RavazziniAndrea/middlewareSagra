use reqwest::blocking::Client;
use rusqlite::{Connection, OpenFlags, Result};
use std::thread::sleep;
use std::time;
use std::time::Duration;

const QUERY: &str = "SELECT
SUM(CASE WHEN ra.desc_tipologia = 'birra' THEN r.quantita ELSE 0 END) AS birre,
SUM(CASE WHEN ra.desc_tipologia = 'drink' THEN r.quantita ELSE 0 END) AS drink,
SUM(CASE WHEN ra.desc_tipologia = 'vino' THEN r.quantita ELSE 0 END) AS vino,
SUM(CASE WHEN ra.desc_tipologia = 'amaro' THEN r.quantita ELSE 0 END) AS amari,
SUM(CASE WHEN ra.desc_tipologia = 'beerpong' THEN r.quantita ELSE 0 END) AS beerpong
FROM ordini ord
JOIN righe r ON ord.id = r.id_ordine
JOIN righe_articoli ra ON r.id = ra.id_riga;";

const BEER_L: f32= 0.5;
const PONG_L: f32= 2.0;
const BOTTLE_L: f32= 0.8;
const DRINK_L: f32= 0.4;
const GLASS_L: f32= 0.3;

struct DbData {
    beers: u32,
    drinks: u32,
    glasses: u32,
    bottles: u32,
    pongs: u32,
}

impl DbData {
    fn new_empty() -> DbData {
        DbData{ beers: 0, drinks: 0, glasses: 0, bottles: 0, pongs: 0 }
    }

    fn get_liters_sum(&self) -> u32 {
        self.beers + self.drinks + self.glasses + self.bottles + self.pongs
    }
}

fn main() -> Result<()> {
    let db_conn= Connection::open_with_flags("fdu2024.db", OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db_conn.busy_timeout(Duration::from_millis(500))?;

    println!("{:?}", db_conn.is_busy());

    let client = Client::builder()
        .build()
        .expect("Error building client");
    let mut old_sum = 0;

    loop {
        let start = time::Instant::now();
        match get_liters_from_db(&db_conn) {
            Ok(sum) => {
                if sum != old_sum {
                    old_sum = sum;
                    println!("{}Sum: {}", chrono::Utc::now().to_rfc2822(), sum);
                    //let _ = do_post_to_server(sum, &client);
                }
            }
            Err(e) => println!("Error while reading: {}", e),
        }

        let enlapsed_millis = start.elapsed().as_millis() as u64;
        let millis_to_wait = std::cmp::max(1000, 3000 - enlapsed_millis);
        sleep(Duration::from_millis(millis_to_wait));
    }
}

fn do_post_to_server(sum: i32, client: &Client) -> Result<()> {
    match client
        .post("localhost")
        .header("X-Client-Code", "abcd")
        .body(sum.to_string())
        .send()
    {
        Ok(resp) if resp.status().is_success() => {
            println!("Send ok");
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

fn get_liters_from_db(connection: &Connection) -> Result<i32> {
    let mut statement = connection.prepare(QUERY)?;
    let sum = statement.query_row([], |row| {
        let result = row.get(0);
        Ok(result.unwrap_or(0))
    })?;

    Ok(sum)
}
