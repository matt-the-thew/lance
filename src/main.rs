use clap::Parser;
use reqwest;
use serde_json;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    name: String,
}

async fn make_request(req_url: &str) -> Result<(), reqwest::Error> {
    // can add indicatif spinner bar to this eventually
    let res = reqwest::get(req_url).await?;
    let body = res.text().await?;

    println!("body: {}", serde_json::to_string_pretty(&body).unwrap());
    Ok(())
}

fn one_line_address_req(address: &str) {
    let address: String = address.to_string().replace(" ", "%").replace(",", "");
    println!("Address is {address}");
    let mut api_endpoint: String = "https://geocoding.geo.census.gov/geocoder/locations/onelineaddress?benchmark=4&format=json&address=".to_string();
    api_endpoint.push_str(&address);
    println!("Parsed req URL: {api_endpoint}");
    make_request(&api_endpoint);
    // Required format: Street Addr., City, State, ZIP
}

// Required format: Unique ID, Street Addr., City, State, ZIP

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    // Find Lat/lng of U.S.'s largest ball of twine
    make_request(
        "https://geocoding.geo.census.gov/geocoder/locations/onelineaddress?benchmark=4&format=json&address=5439%20Fairegrange%20Drive%2C%20Agoura%20Hills%2C%20CA%2C%2091301",
    ).await?;
    Ok(())
}
