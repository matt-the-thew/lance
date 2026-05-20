use clap::Parser;
use curl::easy::{Easy2, Handler, WriteError};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    name: String,
}

struct Collector(Vec<u8>);

impl Handler for Collector {
    fn write(&mut self, data: &[u8]) -> Result<usize, WriteError> {
        self.0.extend_from_slice(data);
        Ok(data.len())
    }
}

fn make_request(req_url: &str) {
    let mut easy = Easy2::new(Collector(Vec::new()));
    easy.get(true).unwrap();
    easy.url(&req_url).unwrap();
    easy.perform().unwrap();

    assert_eq!(
        easy.response_code().unwrap(),
        200,
        "Expected result code 200, received {}",
        easy.response_code().unwrap()
    );
    let contents = easy.get_ref();
    // Print request result DEBUG
    println!("{}", String::from_utf8_lossy(&contents.0));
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

fn main() {
    // Find Lat/lng of U.S.'s largest ball of twine
    one_line_address_req("719 Wisconsin St, Cawker City, KS 67430");
}
