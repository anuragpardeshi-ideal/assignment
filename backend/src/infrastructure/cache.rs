use crate::{application::ports::TaskCache, domain::Task};
use moka::sync::Cache;
use std::time::Duration;
pub struct MemoryTaskCache(Cache<String, Vec<Task>>);
impl MemoryTaskCache {
    pub fn new(ttl: Duration) -> Self {
        Self(
            Cache::builder()
                .max_capacity(1_000)
                .time_to_live(ttl)
                .build(),
        )
    }
}
impl TaskCache for MemoryTaskCache {
    fn get(&self, user: &str) -> Option<Vec<Task>> {
        self.0.get(user)
    }
    fn put(&self, user: &str, tasks: Vec<Task>) {
        self.0.insert(user.to_owned(), tasks);
    }
    fn invalidate(&self, user: &str) {
        self.0.invalidate(user);
    }
}
