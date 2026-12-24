use std::env;

use anyhow::Result;
use dotenvy::dotenv;
use rand::RngExt;
use rusqlite::Connection;
use url::{ParseError, Url};

const ALIAS_MIN: u64 = 62u64.pow(7);
const ALIAS_MAX: u64 = 62u64.pow(8) - 1;

fn main() -> Result<()> {
    dotenv().ok();
    let db = init_db()?;

    let url = "example.com";
    println!("{:?}", normalize_url(url)?);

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
        Err(_) => {
            db.execute(
                "INSERT INTO urls (alias, destination) VALUES (?1, ?2)",
                (&alias, url),
            )?;
            Ok(alias)
        }
        _ => create_shorturl(url, db),
    }
}

fn normalize_url(raw_url: &str) -> Result<String> {
    let url = parse_url(raw_url)?;
    // [TODO]: better URL normalization
    Ok(url.into())
}

fn parse_url(raw_url: &str) -> Result<Url, ParseError> {
    let trimmed = raw_url.trim();

    if trimmed.contains("://") {
        Url::parse(trimmed)
    } else {
        Url::parse(&format!("https://{trimmed}"))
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
