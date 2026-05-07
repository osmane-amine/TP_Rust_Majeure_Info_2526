use std::path::PathBuf;

use pcap::{Capture, Offline};

///
/// --pcap :            Spécifier le fichier PCAP à analyser
/// --interface :       Spécifier l'interface réseau pour la capture en temps réel (incompatible avec --pcap)
/// --cards :           Afficher la liste des interfaces réseau disponibles et quitter le programme
/// --filter :          Spécifier le filtre de capture à appliquer
/// --packet-count :    Spécifier le nombre de paquets à capturer (par défaut 10)
/// --output-format :   Spécifier le format des résultats (JSON, CSV, etc.) (par défaut JSON)
/// --output-file :     Spécifier le nom du fichier de sortie (par défaut results.json)

use clap::{Parser, Args, Subcommand, ValueEnum};

/// Doc comment
#[derive(Parser)]
#[command(CMD ATTRIBUTE)]
#[group(GROUP ATTRIBUTE)]
struct Cli {
    /// Doc comment
    #[arg(ARG ATTRIBUTE)]
    field: UserType,

    #[arg(value_enum, ARG ATTRIBUTE...)]
    field: EnumValues,

    #[command(flatten)]
    delegate: Struct,

    #[command(subcommand)]
    command: Command,
}

/// Doc comment
#[derive(Args)]
#[command(PARENT CMD ATTRIBUTE)]
#[group(GROUP ATTRIBUTE)]
struct Struct {
    /// Doc comment
    #[command(ARG ATTRIBUTE)]
    field: UserType,
}

/// Doc comment
#[derive(Subcommand)]
#[command(PARENT CMD ATTRIBUTE)]
enum Command {
    /// Doc comment
    #[command(CMD ATTRIBUTE)]
    Variant1(Struct),

    /// Doc comment
    #[command(CMD ATTRIBUTE)]
    Variant2 {
        /// Doc comment
        #[arg(ARG ATTRIBUTE)]
        field: UserType,
    }
}

/// Doc comment
#[derive(ValueEnum)]
#[value(VALUE ENUM ATTRIBUTE)]
enum EnumValues {
    /// Doc comment
    #[value(POSSIBLE VALUE ATTRIBUTE)]
    Variant1,
}


fn main() {
    let args = Command::new("MyApp")
        .version("1.0")
        .about("Does awesome things")
        .arg(arg!(--pcap <FILE>)
            .value_parser(value_parser!(PathBuf)))
        .arg(arg!(--interface <FILE>)
            .value_parser(value_parser!(PathBuf)))
        .arg(arg!(--cards)
            .action(ArgAction::SetTrue))
        .arg(arg!(--filter))
        .arg(arg!(--packet-count <VALUE>)
            .value_parser(value_parser!(u16))
            .default_value("10"))
        .arg(arg!(--output-format)
            .default_value("json"))
        .arg(arg!(--output-file <FILE>)
            .default_value("result.json"))
        .get_matches();

    let mut cap_offline:Capture<Offline>;
    if args.get_flag("pcap") {
        match pcap::Capture::from_file(args.get_one::<PathBuf>("pcap").unwrap()) {
            Ok(pcap) => cap_offline = pcap,
            Err(e) => panic!("Could not open pcap capture: {}", e)
        }

        while let Ok(packet) = cap_offline.next_packet() {
            println!("{:?}", packet);
        }
    }
}