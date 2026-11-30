use chrono::{Datelike, Local};
use std::fs::{create_dir_all, File};
use std::io::Write;

fn main() {
    let today = Local::now();
    let year = today.year().to_string().trim().to_owned();
    if today.month() != 12 {
        println!("It is not desember yet!");
        std::process::exit(0);
    }
    let day = format!("{:02}", today.day().to_string().trim())
        .trim()
        .to_owned();
    println!("day {}", day);

    // Input file
    let input_file_path = format!("{}/inputs/{}.txt", year, day);
    println!("{}", input_file_path);
    create_dir_all(format!("{}/inputs", year)).expect("Could not create input directory");
    File::create(&input_file_path).expect("Could not create file");

    // Solution file
    let solution_file_path = format!("{}/src/bin/{}.rs", year, day);
    create_dir_all(format!("{}/src/bin", year)).expect("Could not create solution directory");
    let mut file = File::create(&solution_file_path).expect("Could not create file");
    let template = include_str!("template.rs");
    let template = template.replace("DAY", &day);
    file.write_all(template.as_bytes())
        .expect("Could not write to file");
}
