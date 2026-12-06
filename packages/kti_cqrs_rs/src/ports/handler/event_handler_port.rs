use std::sync::Arc;

use async_trait::async_trait;

use crate::{errors::error::Error, ports::event_port::EventPort};

#[async_trait]
pub trait EventHandlerPort<Event: EventPort, Context: Send + Sync + 'static = ()>:
    Send + Sync
{
    async fn handle(&self, event: Event, context: &Context) -> Result<(), Error>;
}

pub type EventHandler<Event, Context = ()> = Arc<dyn EventHandlerPort<Event, Context>>;
