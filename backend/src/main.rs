use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    backend::composition::launch().await
}
