//use tokio::net::{TcpListener, TcpStream};

mod Blog;
mod NetServer;
mod Utils;
mod message;

#[tokio::main]
async fn main() {
    Utils::out::out_msg("博客服务器启动！");
    Blog::listen().await;
}
