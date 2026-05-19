use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    name: String,
}

fn main() {
    let mut base_url: String =
        String::from("https://https://geocoding.geo.census.gov/geocoder/locations/");
    let args = Args::parse();

    println!("{:?}", args);
    // Connect to geocoding api with curl crate:
    // use curl::easy::Easy;
    // let mut easy = Easy::new();
    // easy.url("https://geocoding.geo.census.gov/geocoder/locations/onelineaddress?benchmark=4&format=json&address=")
    //     .unwrap();
    // easy.write_function(|data| {
    //     stdout().write_all(data).unwrap();
    //     Ok(data.len())
    // })
    // .unwrap();
    // easy.perform().unwrap();
}
