use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    #[allow(dead_code)]
    pub data_dir: PathBuf,
    pub db_path: PathBuf,
    pub uploads_dir: PathBuf,
    pub dev_mode: bool,
    pub dev_user_id: String,
    pub jwt_secret: String,
    #[allow(dead_code)]
    pub allowed_origins: Vec<String>,
    pub max_file_size_bytes: usize,

    // LLM providers (priority: Anthropic > Gemini > DeepSeek > Moonshot > OpenAI > Ollama)
    pub anthropic_api_key: String,
    pub anthropic_model: String,
    pub gemini_api_key: String,
    pub gemini_model: String,
    pub deepseek_api_key: String,
    pub deepseek_model: String,
    pub moonshot_api_key: String,
    pub moonshot_model: String,
    pub openai_api_key: String,
    pub openai_model: String,
    pub ollama_base_url: String,
    pub ollama_model: String,
    pub llm_max_tokens: u32,
    pub llm_temperature: f32,

    // Graph / intelligence parameters
    pub spreading_activation_max_depth: usize,
    pub spreading_activation_decay: f64,
    pub tunnel_discovery_threshold: f64,
    pub confidence_decay_rate: f64,
    pub zero_llm_confidence_threshold: f64,
    pub aaak_token_target: usize,
    pub enable_scheduler: bool,
}

impl Config {
    #[allow(dead_code)]
    pub fn from_env() -> Self {
        Self::from_env_with_options(None, false)
    }

    pub fn from_env_with_options(data_dir_override: Option<PathBuf>, shared_default: bool) -> Self {
        let _ = dotenvy::dotenv();

        let data_dir = data_dir_override
            .or_else(|| env::var("COS_DATA_DIR").ok().filter(|s| !s.is_empty()).map(PathBuf::from))
            .or_else(|| env::var("DATA_DIR").ok().filter(|s| !s.is_empty()).map(PathBuf::from))
            .unwrap_or_else(|| {
                if shared_default {
                    default_shared_data_dir()
                } else {
                    PathBuf::from("data")
                }
            });
        let db_path = env::var("DATABASE_PATH")
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| data_dir.join("cos.db"));
        let uploads_dir = data_dir.join("uploads");

        let allowed_origins = env::var("ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:3000,http://localhost:3001,http://127.0.0.1:3000".into())
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let max_file_size_mb: usize = env_parse("MAX_FILE_SIZE_MB", 50);

        Self {
            host: env_or("HOST", "0.0.0.0"),
            port: env_parse("PORT", 8000),
            data_dir,
            db_path,
            uploads_dir,
            dev_mode: env_bool("DEV_MODE", true),
            dev_user_id: env_or("DEV_USER_ID", "00000000-0000-0000-0000-000000000000"),
            jwt_secret: env_or("JWT_SECRET", &env_or("SECRET_KEY", "change-me-in-production")),
            allowed_origins,
            max_file_size_bytes: max_file_size_mb * 1024 * 1024,

            anthropic_api_key: env_or("ANTHROPIC_API_KEY", ""),
            anthropic_model: env_or("ANTHROPIC_MODEL", "claude-sonnet-4-20250514"),
            gemini_api_key: env_or("GEMINI_API_KEY", ""),
            gemini_model: env_or("GEMINI_MODEL", "gemini-2.5-flash"),
            deepseek_api_key: env_or("DEEPSEEK_API_KEY", ""),
            deepseek_model: env_or("DEEPSEEK_MODEL", "deepseek-chat"),
            moonshot_api_key: env_or("MOONSHOT_API_KEY", ""),
            moonshot_model: env_or("MOONSHOT_MODEL", "moonshot-v1-8k"),
            openai_api_key: env_or("OPENAI_API_KEY", ""),
            openai_model: env_or("OPENAI_MODEL", "gpt-4o-mini"),
            ollama_base_url: env_or("OLLAMA_BASE_URL", ""),
            ollama_model: env_or("OLLAMA_MODEL", "llama3.2"),
            llm_max_tokens: env_parse("LLM_MAX_TOKENS", 2048),
            llm_temperature: env_parse("LLM_TEMPERATURE", 0.3),

            spreading_activation_max_depth: env_parse("SPREADING_ACTIVATION_MAX_DEPTH", 4),
            spreading_activation_decay: env_parse("SPREADING_ACTIVATION_DECAY", 0.6),
            tunnel_discovery_threshold: env_parse("TUNNEL_DISCOVERY_THRESHOLD", 0.35),
            confidence_decay_rate: env_parse("CONFIDENCE_DECAY_RATE", 0.02),
            zero_llm_confidence_threshold: env_parse("ZERO_LLM_CONFIDENCE_THRESHOLD", 0.72),
            aaak_token_target: env_parse("AAAK_COMPRESSION_TARGET", 200),
            enable_scheduler: env_bool("ENABLE_SCHEDULER", true),
        }
    }

    #[cfg(test)]
    pub fn for_test(data_dir: PathBuf) -> Self {
        let mut cfg = Self::from_env();
        cfg.db_path = data_dir.join("test_cos.db");
        cfg.uploads_dir = data_dir.join("uploads");
        cfg.data_dir = data_dir;
        cfg.enable_scheduler = false;
        cfg.anthropic_api_key.clear();
        cfg.gemini_api_key.clear();
        cfg.deepseek_api_key.clear();
        cfg.moonshot_api_key.clear();
        cfg.openai_api_key.clear();
        cfg.ollama_base_url.clear();
        cfg
    }
}

fn env_or(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_parse<T: std::str::FromStr>(key: &str, default: T) -> T {
    env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn env_bool(key: &str, default: bool) -> bool {
    match env::var(key).ok().map(|s| s.to_lowercase()).as_deref() {
        Some("1" | "true" | "yes" | "on") => true,
        Some("0" | "false" | "no" | "off") => false,
        _ => default,
    }
}

pub fn user_home_dir() -> Option<PathBuf> {
    env::var_os("HOME")
        .or_else(|| env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

pub fn default_shared_data_dir() -> PathBuf {
    user_home_dir()
        .map(|h| h.join(".cognitive-os").join("data"))
        .unwrap_or_else(|| PathBuf::from("data"))
}
