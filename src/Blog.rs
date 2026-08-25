//Blog.rs
use tokio::net::{TcpListener, TcpStream};

use common_rust::{NetServer, Utils};

const LISTEN_ADDERS: &str = "0.0.0.0:60919";

pub async fn listen() {
    Utils::out::out_msg(&format!("正在监听{}端口，等待连接", LISTEN_ADDERS));

    //绑定端口
    let listen = match TcpListener::bind(LISTEN_ADDERS).await {
        Ok(l) => l,
        Err(e) => {
            Utils::out::out_err(&format!("绑定失败：{}", e));
            return;
        }
    };

    loop {
        // 同时等待 accept 和退出信号
        tokio::select! {
            result = listen.accept() => {
                match result {
                    Ok((sock, addr)) => {
                        Utils::out::out_msg(&format!("网关已经连接，{}", addr));
                        tokio::spawn(handle_connection(sock));
                    }
                    Err(e) => {
                        Utils::out::out_err(&format!("接受连接失败：{}", e));
                    }
                }
            }
            _ = Utils::exit::wait_exit_async() => {
                Utils::out::out_msg("检测到退出信号，服务器停止监听");
                break;
            }
        }
    }
}
async fn handle_connection(mut stream: TcpStream) {
    loop {
        //用NetServer的读数据
        let (msg_id, msg) = match NetServer::read_frame(&mut stream).await {
            Ok(v) => v,
            Err(e) => {
                Utils::out::out_err(&format!("读取失败：{}", e));
                break;
            }
        };

        //网关传来的命令
        let cmd = String::from_utf8_lossy(&msg).trim().to_string();

        //撰写返回json
        let json = route(&cmd);

        // 用 NetServer 的帧协议回数据
        if let Err(e) = NetServer::write_frame(&mut stream, msg_id, json.as_bytes()).await {
            Utils::out::out_err(&format!("回传失败: {}", e));
            break;
        }
    }
    Utils::out::out_msg("连接关闭");
}

// ============ mock 路由 ============
fn route(cmd: &str) -> String {
    match cmd {
        // 文章列表
        "GetArticleList" | "/api/articles" => mock_article_list(),

        // 文章详情：GetArticle:hello-world
        c if c.starts_with("GetArticle:") => {
            let slug = c.trim_start_matches("GetArticle:").trim();
            mock_article_detail(slug)
        }

        // 文章详情：/api/articles/hello-world
        c if c.starts_with("/api/articles/") => {
            let slug = c.trim_start_matches("/api/articles/").trim();
            mock_article_detail(slug)
        }

        // 健康检查
        "GetHealth" | "health" => {
            r#"{"status":"ok","service":"blog-rust","mode":"mock"}"#.to_string()
        }

        other => format!(
            r#"{{"code":404,"msg":"unknown cmd","received":"{}"}}"#,
            other
        ),
    }
}

// ============ mock 数据 ============

fn mock_article_list() -> String {
    r#"[
        {
            "slug": "hello-world",
            "title": "Hello World",
            "date": "2024-01-01",
            "tags": ["intro", "rust"],
            "summary": "第一篇博客"
        },
        {
            "slug": "blog-architecture",
            "title": "博客架构设计",
            "date": "2024-02-15",
            "tags": ["architecture", "design"],
            "summary": "网关 + 微服务架构"
        }
    ]"#
    .to_string()
}

fn mock_article_detail(slug: &str) -> String {
    match slug {
        "hello-world" => r#"{
            "slug": "hello-world",
            "title": "Hello World",
            "date": "2024-01-01",
            "tags": ["intro", "rust"],
            "content": "这是第一篇博客。\n\n由 Rust 博客服务直接返回的模拟数据。"
        }"#
        .to_string(),

        "blog-architecture" => r#"{
            "slug": "blog-architecture",
            "title": "博客架构设计",
            "date": "2024-02-15",
            "tags": ["architecture", "design"],
            "content": "Vue -> 网关 -> Rust 博客服务。\n\n当前为 mock 模式，尚未接入 MySQL。"
        }"#
        .to_string(),

        _ => format!(
            r#"{{"code":404,"msg":"article not found","slug":"{}"}}"#,
            slug
        ),
    }
}
