use criterion::{criterion_group, criterion_main, Criterion};
use reqwest::Client;
use serde_json::json;

fn bench_create(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    c.bench_function("create_todo_http", |b| {
        b.to_async(&rt).iter(|| async {
            let client = Client::new();
            let payload = json!({"title":"bench","description":"bench"});
            let _ = client.post("http://127.0.0.1:8080/todos").json(&payload).send().await;
        });
    });
}

criterion_group!(benches, bench_create);
criterion_main!(benches);
