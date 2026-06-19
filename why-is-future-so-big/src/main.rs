fn main() {
    let fut = async {
        let resp = reqwest::get("http://example.com").await.unwrap();
        let body = resp.text().await.unwrap();
        println!("{body}");
    };
    println!("{}", size_of_val(&fut));
}
