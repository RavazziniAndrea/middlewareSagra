use reqwest::blocking::Client;
use rusqlite::{Connection, OpenFlags, Result};
use std::thread::sleep;
use std::time::Duration;

const QUERY: &str = "SELECT r.quantita AS qta, r.descrizione AS tipo FROM ordini ord JOIN righe r ON ord.id = r.id_ordine JOIN righe_articoli ra ON r.id = ra.id_riga WHERE ra.desc_tipologia = 'alcool' OR ra.desc_tipologia = 'super'";

fn main() -> Result<()> {
    let connection = Connection::open_with_flags("fdu2024.db", OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.busy_timeout(Duration::from_millis(500));

    let client = Client::builder().build().expect("Error building client");
    let mut old_sum = 0;

    loop {
        match get_value_sum(&connection) {
            Ok(sum) => {
                if sum != old_sum {
                    old_sum = sum;
                    println!("{}Sum: {}", chrono::Utc::now().to_rfc2822(), sum);
                    do_post_to_server(sum, &client);
                }
            }
            Err(e) => println!("Error while reading: {}", e),
        }

        sleep(Duration::from_secs(3));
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

fn get_value_sum(connection: &Connection) -> Result<i32> {
    let mut statement = connection.prepare(QUERY)?;
    let sum = statement.query_row([], |row| {
        let result = row.get(0);
        Ok(result.unwrap_or(0))
    })?;

    Ok(sum)
}
