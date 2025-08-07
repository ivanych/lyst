use lyst::input::args::Args;

fn main() {
    // Прочитать аргументы командной строки
    let args = Args::argsparse();

    println!("{:#?}", args)
}
