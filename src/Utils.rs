// Utils.rs

//服务器的ID
pub static service_ID: AtomicI32 = AtomicI32::new(0);

//初始化控制台
pub fn init() {}

//时间
pub mod Time {
    use chrono::Local;

    //当前时间
    pub fn NowTime() -> String {
        Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    }

    //当前日期
    pub fn NowDay() -> String {
        Local::now().format("%Y-%m-%d").to_string();
    }
}

//输出
mod Out{
    pub fn Out_Msg("[{}]")
}