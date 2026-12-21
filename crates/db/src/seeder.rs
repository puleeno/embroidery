use embroidery_core::error::AppError;
use async_trait::async_trait;
use tracing::info;

pub trait Seed: Send + Sync {
    fn name(&self) -> &str;
}

#[async_trait]
pub trait SeedRunner: Send + Sync {
    async fn run(&self, db: &crate::connection::Database) -> Result<(), AppError>;
}

pub struct Seeder {
    seeds: Vec<Box<dyn Seed>>,
    runners: Vec<Box<dyn SeedRunner>>,
}

impl Seeder {
    pub fn new() -> Self {
        Self {
            seeds: Vec::new(),
            runners: Vec::new(),
        }
    }

    pub fn register_seed(mut self, seed: Box<dyn Seed>) -> Self {
        self.seeds.push(seed);
        self
    }

    pub fn register_runner(mut self, runner: Box<dyn SeedRunner>) -> Self {
        self.runners.push(runner);
        self
    }

    pub async fn run_all(&self, db: &crate::connection::Database) -> Result<(), AppError> {
        for seed in &self.seeds {
            info!("Running seeder: {}", seed.name());
        }
        for runner in &self.runners {
            runner.run(db).await?;
        }
        Ok(())
    }
}

impl Default for Seeder {
    fn default() -> Self {
        Self::new()
    }
}
