use serde_derive::Deserialize;

struct Serve {
}

#[derive(Default, Deserialize)]
struct Config {
    #[serde(default="default_serve")]
    s: Serve,
}

fn default_serve() -> Serve {
    Serve{}
}

fn main() {}
