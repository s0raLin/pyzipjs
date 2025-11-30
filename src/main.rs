use std::fs;

use clap::{Arg, Command};

fn main() {
    let mathes = Command::new("pyzipjs")
    .version("0.1.0")
    .author("Cang-Li <clang2025@2925.com>")
    .about("合并Js和Python文件")
    .arg(
        Arg::new("py")
        .value_name("PYTHON")
        .help("Python文件路径")
        .required(true)
        // .num_args(1..)
    )
    .arg(
        Arg::new("js")
        .value_name("JAVASCRIPT")
        .help("Js文件路径")
        .required(true)
        // .num_args(1..)
    )
    .arg(
        Arg::new("out")
        .value_name("OUTPUT")
        .help("输出文件路径")
        .required(false)
    ).get_matches();

    let py = mathes
        .get_many::<String>("py")
        .unwrap()
        .map(|x| String::from(x))
        .collect::<Vec<String>>();

    let js = mathes.get_many::<String>("js")
    .unwrap()
    .map(|x| String::from(x))
    .collect::<Vec<String>>();

    let pycode = py
        .iter()
        .map(|x| fs::read_to_string(x).unwrap())
        .collect::<Vec<String>>();

    let jscode = js
        .iter()
        .map(|x| fs::read_to_string(x).unwrap())
        .collect::<Vec<String>>();



    let raw = format!(r##"
        1 // 1, """
        {}
        /* """
        {}
        # */
    "##, jscode.join("\n"), pycode.join("\n"));
    let res = raw
        .lines()
        .map(|l| l.trim_start())
        .collect::<Vec<_>>()
        .join("\n");

    let out = match mathes.get_one::<String>("out") {
        Some(x) => String::from(x),
        None => String::from("out.py")
    };

    fs::write(out, res).unwrap();
}
