//! 生成 OpenAPI JSON（契约事实来源）并打印到 stdout。
//! 用法: cargo run -p kb-server --example gen-openapi > apps/server/openapi.json
fn main() {
    match kb_server::api::api_doc().to_pretty_json() {
        Ok(json) => println!("{json}"),
        Err(err) => {
            eprintln!("序列化失败: {err}");
            std::process::exit(1);
        }
    }
}
