use std::fmt::format;

//Blog.rs
use tokio::net::{TcpListener, TcpStream};

use common_rust::{NetServer, Utils};

//proto
use protobuf::Message;

use crate::generated::get_articles;

// 定义监听端口
const LISTEN_IP: &str = "0.0.0.0";

//博客的路由
const ARTICLES_DIR: &str = "../BlogData/article";

pub async fn listen(listen_port: &str) {
    Utils::out::out_msg(&format!("正在监听{}端口，等待连接", listen_port));

    //构造端口
    let listen_adders = format!("{}:{}", LISTEN_IP, listen_port);

    //绑定端口
    let listen = match TcpListener::bind(listen_adders).await {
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

//读数据并返回的回调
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

#[derive(serde::Serialize, serde::Deserialize)]
struct ArticleHead {
    #[serde(default)]
    slug: String,
    title: String,
    date: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    summary: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct OldArticleHead {
    title: String,
    description: String,
    date: String,
    lastmod: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct ArticleData {
    head: ArticleHead,
    content: String,
}

//解析.md文件，获得头部（default_slug：文件名，用于旧文件缺 slug 时兜底）
fn parse_md(article: &str, default_slug: &str) -> Option<(ArticleHead, String)> {
    //检查是否以"---"开头
    let rest = article.strip_prefix("---")?;
    //查找第二个"---"，分成 YAML 头和正文
    let (meta_raw, content) = rest.split_once("---")?;
    let meta_raw = meta_raw.trim();

    // 先尝试新格式解析（title/date/tags/slug/summary）
    let mut head: ArticleHead = match serde_yaml::from_str(meta_raw) {
        Ok(h) => h,
        Err(_) => {
            // ---- 新格式失败，再尝试旧格式 ----
            // 注意：old 解析失败时才返回 None，不是直接 ? 掉整个函数
            let old: OldArticleHead = serde_yaml::from_str(meta_raw).ok()?;
            ArticleHead {
                slug: default_slug.to_string(),
                title: old.title,
                date: old.date,
                tags: Vec::new(),
                summary: old.description,
            }
        }
    };

    // 无论新旧，slug 为空时用文件名兜底
    if head.slug.is_empty() {
        head.slug = default_slug.to_string();
    }

    // 如果 summary 为空，尝试从旧格式的 description 补充
    if head.summary.is_empty() {
        if let Ok(old) = serde_yaml::from_str::<OldArticleHead>(meta_raw) {
            head.summary = old.description;
        }
    }

    // 返回头部和正文
    Some((head, content.trim().to_string()))
}

//读取头部的数据
fn read_all_metas() -> Vec<ArticleHead> {
    //定义对应的头文件数组
    let mut list = Vec::new();
    //按顺序依次获取到路径下的文件名
    let entries = match std::fs::read_dir(ARTICLES_DIR) {
        Ok(entries) => entries,
        Err(_) => {
            Utils::out::out_err(&format!("无法读取目录: {}", ARTICLES_DIR));
            return list;
        }
    };

    //依次遍历md文件
    for entry in entries.flatten() {
        //获得文件的路径
        let path = entry.path();
        // 只处理 .md 文件
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }

        //读取文件
        if let Ok(raw) = std::fs::read_to_string(&path) {
            // 用文件名（去掉扩展名）作为缺 slug 时的兜底值
            let default_slug = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            //给头部赋值
            if let Some((meta, _)) = parse_md(&raw, default_slug) {
                //加入到数组里
                list.push(meta);
            }
        }
    }
    return list;
}

// 读取单个文章（头部 + 正文），slug 就是文件名
fn read_article(slug: &str) -> Option<ArticleData> {
    // 构建安全的读取路径
    let safe_slug = slug.replace(['/', '\\', '.'], "");
    let path = format!("{}/{}.md", ARTICLES_DIR, safe_slug);

    //读取数据
    let raw = std::fs::read_to_string(&path).ok()?;
    let (head, content) = parse_md(&raw, slug)?;

    Some(ArticleData { head, content })
}

// ============ 路由 ============
fn route(cmd: &str) -> String {
    match cmd {
        // 文章列表
        "/api/articles/meta" => {
            let list = read_all_metas();
            serde_json::to_string(&list)
                .unwrap_or_else(|_| r#"{"code":500,"msg":"json error"}"#.to_string())
        }

        // 文章详情：/api/articles/hello-world
        c if c.starts_with("/api/articles/") => {
            //trim去除指定的字段，空着为去除空格
            let slug = c.trim_start_matches("/api/articles/").trim();
            match read_article(slug) {
                Some(detail) => serde_json::to_string(&detail)
                    .unwrap_or_else(|_| r#"{"code":500,"msg":"json error"}"#.to_string()),
                None => format!(
                    r#"{{"code":404,"msg":"article not found","slug":"{}"}}"#,
                    slug
                ),
            }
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
