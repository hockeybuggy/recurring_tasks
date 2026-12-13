use std::fs::File;
use std::io::prelude::*;
use std::path::Path;
use std::process;

extern crate clap;
use clap::{Arg, Command};

use pulldown_cmark::{Options, Parser, html};

use recurring_tasks::run_from_task_file;

const ABOUT_BLERB: &str = "
This project outputs a task list given a schedule.
";

fn main() {
    let matches = Command::new("Recurring tasks")
        .version("0.1.0")
        .author("Douglas Anderson <hockeybuggy@gmail.com>")
        .about(ABOUT_BLERB)
        .arg(
            Arg::new("tasks")
                .help("Sets the input task file to use")
                .num_args(1)
                .short('t')
                .long("tasks")
                .required(true),
        )
        .get_matches();

    let source_path = Path::new(matches.get_one::<String>("tasks").unwrap());
    println!("\nUsing input file: {}\n", source_path.to_str().unwrap());

    let (subject, body) = match run_from_task_file(source_path) {
        Ok(output) => output,
        Err(error) => {
            eprintln!("Error: {}", error);
            process::exit(1);
        }
    };

    let mut subject_file = File::create("subject.txt").unwrap();
    println!("Using output subject file: subject.txt");
    subject_file.write_all(subject.as_bytes()).unwrap();

    let mut body_file = File::create("body.md").unwrap();
    println!("Using output body file: body.md");
    body_file.write_all(body.as_bytes()).unwrap();

    // Set up options and parser. Strikethroughs are not part of the CommonMark standard
    // and we therefore must enable it explicitly.
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);

    let parser = Parser::new_ext(&body, options);

    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    let mut body_file = File::create("body.html").unwrap();
    println!("Using output body html file: body.html");
    body_file.write_all(html_output.as_bytes()).unwrap();
}
