//use tokio::net::{TcpListener, TcpStream};

mod Blog;

mod generated;

use std::string;

use common_rust::Utils;

#[tokio::main]
async fn main() {
    Utils::out::out_msg("博客服务器启动！");

    let port = "26913";

    // 启动服务器监听任务
    let server_task = tokio::spawn(Blog::listen(port));

    // 监听 Ctrl+C 信号，优雅退出
    match tokio::signal::ctrl_c().await {
        Ok(()) => {
            Utils::out::out_msg("收到退出信号（Ctrl+C），正在优雅退出...");
            // 触发退出信号，Blog::listen 中的检查会感知到
            Utils::exit::recv_exit();
        }
        Err(e) => {
            Utils::out::out_err(&format!("监听 Ctrl+C 失败：{}", e));
            Utils::exit::recv_exit();
        }
    }

    // 等待服务器任务优雅退出
    let _ = server_task.await;

    Utils::out::out_msg("博客服务器已退出");
}
