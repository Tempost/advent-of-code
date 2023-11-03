use anyhow::Result;
use reqwest::{blocking::Client, cookie::Jar, Url};
use std::{env, fs, io::Read, io::Write, sync::Arc, time::Duration};

pub fn get_puzzle(year: i32, day: i32) -> Result<String> {
    let dir = env::current_dir().unwrap();
    if !dir.as_path().ends_with("advent-of-code") {
        eprintln!("Please run from root workspace.");
        std::process::exit(1);
    }

    // Check 'cache' for puzzle inputs
    if let Ok(mut file) = fs::File::open(format!(".inputs/{}day{}.txt", year, day)) {
        println!("Fetching puzzle from cache.");
        let mut input = String::new();
        file.read_to_string(&mut input)?;
        return Ok(input);
    }

    println!("Fetching puzzle from site.");
    // Not in current cache, then fetch the input with cookie
    let mut cookie_file = fs::File::open(".cookie")
        .expect("Please get cookie from AoC website, program is looking for file named 'cookie'");
    let mut session_cookie = String::new();
    cookie_file.read_to_string(&mut session_cookie)?;

    // Create cookie in rust, make request with cookie, read data to string
    // return string
    let cookie = format!(
        "session={}, Domain=.adventofcode.com",
        session_cookie.trim()
    );
    let domain = "https://adventofcode.com/".parse::<Url>().unwrap();

    let jar = Jar::default();
    jar.add_cookie_str(cookie.as_str(), &domain);

    let client = Client::builder()
        .cookie_provider(Arc::new(jar))
        .timeout(Duration::from_secs(10))
        .build()?;

    let req_url = format!("https://adventofcode.com/{}/day/{}/input", year, day);
    let resp = client.get(req_url).send()?.error_for_status()?.text()?;

    fs::create_dir_all(".inputs/")?;
    let mut new_input_file = fs::File::create(format!(".inputs/{}day{}.txt", year, day))?;

    if resp.len() != new_input_file.write(resp.as_ref())? {
        panic!("Failed to complete writing the file.")
    }

    Ok(resp)
}
