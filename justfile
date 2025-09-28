set shell := ["pwsh", "-c"]

client:
    cd "./app" && trunk serve --release

server:
    cargo watch -w server -- cargo run --release
