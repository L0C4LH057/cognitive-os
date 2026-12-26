use crate::config::Config;
use crate::db::Database;
use crate::graph::GraphEngine;
use crate::intelligence::llm::LLMRouter;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub db: Database,
    pub graph: GraphEngine,
    pub llm: LLMRouter,
}
