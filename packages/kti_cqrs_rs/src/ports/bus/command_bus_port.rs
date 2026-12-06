use async_trait::async_trait;

use crate::{errors::error::Error, ports::command_port::CommandPort};

#[async_trait]
pub trait CommandBusPort: Send + Sync {
    async fn send<Command, Context>(
        &self,
        command: Command,
        context: &Context,
    ) -> Result<Command::Output, Error>
    where
        Command: CommandPort,
        Context: Send + Sync + 'static;
}
