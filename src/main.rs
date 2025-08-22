use reqwest::blocking::Client;
use rusqlite::{Connection, OpenFlags, Result};
use std::thread::sleep;
use std::time;
use std::time::Duration;

const BEERS: &str = "birre";
const BEER_L: f32= 0.5;
const PONG: &str = "beerpong";
const PONG_L: f32= 2.0;
const DRINKS: &str = "drinks";
const DRINK_L: f32= 0.4;
const WINE: &str = "vino";
const BOTTLE_L: f32= 0.8;
const GLASSES: &str = "amari";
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
        ((self.beers as f32 * BEER_L) +
        (self.drinks as f32 * DRINK_L) +
        (self.glasses as f32 * GLASS_L) +
        (self.bottles as f32 * BOTTLE_L) +
        (self.pongs as f32 * PONG_L)) as u32
    }
}

fn main() -> Result<()> {
    //TODO Put everything in a config file!!
    let db_conn= Connection::open_with_flags("fdu2024.db", OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db_conn.busy_timeout(Duration::from_millis(500))?;

    let client = Client::builder()
        .build()
        .expect("Error building client");
    let mut old_sum = 0;

    loop {
        let start = time::Instant::now();
        //TODO dont compare sums but DbData (?)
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

        let elapsed_millis = start.elapsed().as_millis() as u64;
        let millis_to_wait = std::cmp::max(1000, 3000 - elapsed_millis);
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

fn get_liters_from_db(db_conn: &Connection) -> Result<u32> {
    let query: String= format!("SELECT
SUM(CASE WHEN ra.desc_tipologia = 'birra' THEN r.quantita ELSE 0 END) AS {BEERS},
SUM(CASE WHEN ra.desc_tipologia = 'drink' THEN r.quantita ELSE 0 END) AS {DRINKS},
SUM(CASE WHEN ra.desc_tipologia = 'vino' THEN r.quantita ELSE 0 END) AS {WINE},
SUM(CASE WHEN ra.desc_tipologia = 'amaro' THEN r.quantita ELSE 0 END) AS {GLASSES},
SUM(CASE WHEN ra.desc_tipologia = 'beerpong' THEN r.quantita ELSE 0 END) AS {PONG}
FROM ordini ord
JOIN righe r ON ord.id = r.id_ordine
JOIN righe_articoli ra ON r.id = ra.id_riga;");
    let mut statement = db_conn.prepare(query.as_str())?;
    let sum = statement.query_row([], |row| {
        let data = DbData {
            beers: row.get({BEERS}).unwrap_or(0),
            glasses: row.get({GLASSES}).unwrap_or(0),
            drinks: row.get({DRINKS}).unwrap_or(0),
            pongs: row.get({PONG}).unwrap_or(0),
            bottles: row.get({WINE}).unwrap_or(0),
        };
        let result = data.get_liters_sum();
        Ok(result)
    })?;

    Ok(sum)
}
