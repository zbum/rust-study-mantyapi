use std::time::Instant;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = "https://httpbin.org/get";
    let response = reqwest::get(url).await?;
    let status = response.status();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("(none)");

    let content_type = content_type.to_string();
    let body = response.text().await?;

    println!("status: {}", status);
    println!("content-type: {}", content_type);
    println!("body length: {} bytes", body.len());

    let client = reqwest::Client::new();
    let urls = vec![
        "https://httpbin.org/delay/1", // 1초 지연 응답
        "https://httpbin.org/delay/1",
        "https://httpbin.org/delay/1",
    ];

    // (a) 순차
    let start = Instant::now();
    for url in &urls {
        let status = fetch_status(&client, url).await?;
        println!("seq {} -> {}", url, status);
    }
    println!("sequential total: {:?}", start.elapsed());

    // (b) 동시 (tokio::join! 대신 tokio::try_join!로 — Result 다루는 버전)
    let start = Instant::now();
    let (a, b, c) = tokio::try_join!(
        fetch_status(&client, urls[0]),
        fetch_status(&client, urls[1]),
        fetch_status(&client, urls[2]),
    )?;
    println!("concurrent: {} {} {}", a, b, c);
    println!("concurrent total: {:?}", start.elapsed());

    Ok(())
}

async fn fetch_status(client: &reqwest::Client, url: &str) -> Result<u16, reqwest::Error> {
    let resp = client.get(url).send().await?;
    Ok(resp.status().as_u16())
}
