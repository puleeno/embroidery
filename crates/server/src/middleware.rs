use actix_web::middleware::Logger;

pub fn logger_middleware() -> Logger {
    Logger::default()
}

pub fn request_logger_middleware() -> Logger {
    Logger::default()
}
