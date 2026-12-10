use async_trait::async_trait;

use crate::{errors::error::Error, ports::query_port::QueryPort};

#[async_trait]
pub trait QueryBusPort: Send + Sync {
    async fn send<Query, Context>(
        &self,
        query: Query,
        context: &Context,
    ) -> Result<Query::Output, Error>
    where
        Query: QueryPort,
        Context: Send + Sync + 'static;
}
