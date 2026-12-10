use async_trait::async_trait;

use crate::{
    errors::error::Error,
    ports::{command_port::CommandPort, event_port::EventPort, query_port::QueryPort},
};

#[async_trait]
pub trait ServiceBusPort: Send + Sync {
    async fn command<Command, Context>(
        &self,
        command: Command,
        context: &Context,
    ) -> Result<Command::Output, Error>
    where
        Command: CommandPort,
        Context: Send + Sync + 'static;

    async fn query<Query, Context>(
        &self,
        query: Query,
        context: &Context,
    ) -> Result<Query::Output, Error>
    where
        Query: QueryPort,
        Context: Send + Sync + 'static;

    async fn event<Event, Context>(&self, event: Event, context: &Context)
    where
        Event: EventPort,
        Context: Send + Sync + 'static;
}
