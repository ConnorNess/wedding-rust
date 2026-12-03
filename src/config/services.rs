use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Deployment {
    #[env("WEDDING_TRUSTED_PROXIES")]
    pub trusted_proxies: Option<String>,
}

#[derive(Clone, Section)]
pub struct AdminBootstrap {
    #[env("WEDDING_ADMIN_NAME")]
    pub name: Option<String>,
    #[env("WEDDING_ADMIN_USERNAME")]
    pub username: Option<String>,
    #[env("WEDDING_ADMIN_EMAIL")]
    pub email: Option<String>,
    #[env("WEDDING_ADMIN_PASSWORD_FILE")]
    pub password_file: Option<std::path::PathBuf>,
}
