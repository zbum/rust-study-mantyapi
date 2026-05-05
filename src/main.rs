use std::time::Instant;
use tokio::time::{sleep, Duration};

async fn slow_task(name: &str, secs: u64) {
    println!("[{}] start", name);
    sleep(Duration::from_secs(secs)).await;
    println!("[{}] done after {}s", name, secs);
}

#[tokio::main]
async fn main() {
    // (a) 순차실행
    let start = Instant::now();
    slow_task("A", 2).await;
    slow_task("B", 2).await;
    println!("sequential: {:?}", start.elapsed());

    // (b) 동시실행
    let start = Instant::now();
    tokio::join!(slow_task("C", 2), slow_task("D", 2),);
    println!("concurrent: {:?}", start.elapsed());

    // (c)
    let start = Instant::now();
    let f1 = slow_task("E", 2);
    let f2 = slow_task("F", 2);
    f1.await;
    f2.await;
    println!("uses .await sequentially: {:?}", start.elapsed());
}
