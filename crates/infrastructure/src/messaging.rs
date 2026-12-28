//! Messaging infrastructure

use async_trait::async_trait;
use domain::errors::{DomainError, DomainResult};

#[async_trait]
pub trait MessageQueue: Send + Sync {
    async fn publish(&self, topic: &str, message: &[u8]) -> DomainResult<()>;
    async fn subscribe(
        &self,
        topic: &str,
        handler: Box<dyn Fn(&[u8]) -> DomainResult<()> + Send + Sync>,
    ) -> DomainResult<()>;
}

pub struct NullMessageQueue;

#[async_trait]
impl MessageQueue for NullMessageQueue {
    async fn publish(&self, _topic: &str, _message: &[u8]) -> DomainResult<()> {
        Ok(())
    }

    async fn subscribe(
        &self,
        _topic: &str,
        _handler: Box<dyn Fn(&[u8]) -> DomainResult<()> + Send + Sync>,
    ) -> DomainResult<()> {
        Ok(())
    }
}

pub fn create_message_queue() -> Box<dyn MessageQueue> {
    Box::new(NullMessageQueue)
}


