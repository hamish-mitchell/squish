use std::env;

use dotenvy::dotenv;
use rand::RngExt;
use rusqlite::{Connection, Error, Result};

const ALIAS_MIN: u64 = 62u64.pow(7);
const ALIAS_MAX: u64 = 62u64.pow(8) - 1;

fn main() -> Result<()> {
    dotenv().ok();
    let db = init_db()?;

    let alias = create_shorturl("https://wiki.archlinux.org", &db)?;

    Ok(())
}

fn init_db() -> Result<Connection> {
    let path = env::var("DATABASE_PATH").unwrap_or("./squish.db".to_string());
    let db = Connection::open(path)?;

    db.execute(
        "CREATE TABLE IF NOT EXISTS urls (
                id          INTEGER PRIMARY KEY,
                alias       TEXT NOT NULL UNIQUE,
                destination TEXT NOT NULL
            )",
        (),
    )?;

    Ok(db)
}

fn create_shorturl(url: &str, db: &Connection) -> Result<String> {
    let alias = generate_alias();
    // Maybe refactor this at some point, error is the success path.
    match get_destination(&alias, db) {
        Err(Error::QueryReturnedNoRows) => {
            db.execute(
                "INSERT INTO urls (alias, destination) VALUES (?1, ?2)",
                (&alias, url),
            )?;
            Ok(alias)
        }
        _ => create_shorturl(url, db),
    }
}

fn get_destination(alias: &str, db: &Connection) -> Result<String> {
    let dest = db.query_one(
        "SELECT destination
               FROM urls
              WHERE alias = (?1)",
        (alias,),
        |r| r.get::<_, String>(0),
    )?;

    Ok(dest)
}

fn generate_alias() -> String {
    let seed = rand::rng().random_range(ALIAS_MIN..=ALIAS_MAX);
    base62::encode(seed)
}
