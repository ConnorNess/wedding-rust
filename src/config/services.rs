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
