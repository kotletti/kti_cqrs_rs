use async_trait::async_trait;

use crate::ports::event_port::EventPort;

#[async_trait]
pub trait EventBusPort: Send + Sync {
    async fn send<Event, Context>(&self, event: Event, context: &Context)
    where
        Event: EventPort,
        Context: Send + Sync + 'static;
}
