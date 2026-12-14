use auxior::{App, AppConfig};

fn main() -> std::io::Result<()> {
    let config = AppConfig::new();
    let app = App::with_config(config);
asa

    Ok(())
}
