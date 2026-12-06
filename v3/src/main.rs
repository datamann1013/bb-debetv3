use bbdebet3::kernel::Kernel;
use bbdebet3::http;

#[tokio::main]
async fn main() {
    let kernel = Kernel::new_with_test_data();
    let app = http::app(kernel);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("BBdebet3 running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
