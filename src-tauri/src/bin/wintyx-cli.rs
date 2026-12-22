fn main() {
    std::process::exit(wintyx_lib::cli_main(std::env::args().skip(1).collect()));
}
