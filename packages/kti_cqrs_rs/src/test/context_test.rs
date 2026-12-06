use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use async_trait::async_trait;

use crate::{
    adapters::{
        command_bus_adapter::CommandBusAdapter, event_bus_adapter::EventBusAdapter,
        query_bus_adapter::QueryBusAdapter,
    },
    errors::error::Error,
    ports::{
        bus::{
            command_bus_port::CommandBusPort, event_bus_port::EventBusPort,
            query_bus_port::QueryBusPort,
        },
        command_port::CommandPort,
        event_port::EventPort,
        handler::{
            command_handler_port::CommandHandlerPort, event_handler_port::EventHandlerPort,
            query_handler_port::QueryHandlerPort,
        },
        query_port::QueryPort,
    },
};

struct UserContext {
    name: &'static str,
    events: AtomicUsize,
}

impl UserContext {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            events: AtomicUsize::new(0),
        }
    }
}

struct GreetCommand;

impl CommandPort for GreetCommand {
    type Output = String;
}

struct NameQuery;

impl QueryPort for NameQuery {
    type Output = &'static str;
}

struct SeenEvent;

impl EventPort for SeenEvent {}

struct ContextHandler;

#[async_trait]
impl CommandHandlerPort<GreetCommand, UserContext> for ContextHandler {
    async fn handle(&self, _command: GreetCommand, context: &UserContext) -> Result<String, Error> {
        Ok(format!("Hello, {}", context.name))
    }
}

#[async_trait]
impl QueryHandlerPort<NameQuery, UserContext> for ContextHandler {
    async fn handle(
        &self,
        _query: NameQuery,
        context: &UserContext,
    ) -> Result<&'static str, Error> {
        Ok(context.name)
    }
}

#[async_trait]
impl EventHandlerPort<SeenEvent, UserContext> for ContextHandler {
    async fn handle(&self, _event: SeenEvent, context: &UserContext) -> Result<(), Error> {
        context.events.fetch_add(1, Ordering::SeqCst);

        Ok(())
    }
}

#[tokio::test]
async fn should_pass_context_to_command_handler() -> Result<(), Error> {
    let bus = CommandBusAdapter::builder()
        .register(ContextHandler)
        .build()?;

    let context = UserContext::new("Daria");

    assert_eq!(bus.send(GreetCommand, &context).await?, "Hello, Daria");

    Ok(())
}

#[tokio::test]
async fn should_pass_context_to_query_handler() -> Result<(), Error> {
    let bus = QueryBusAdapter::builder()
        .register(ContextHandler)
        .build()?;

    assert_eq!(
        bus.send(NameQuery, &UserContext::new("Andrey")).await?,
        "Andrey"
    );

    Ok(())
}

#[tokio::test]
async fn should_pass_context_to_event_handler() -> Result<(), Error> {
    let bus = EventBusAdapter::builder()
        .register(ContextHandler)
        .build()?;

    let context = UserContext::new("Kirill");

    bus.send(SeenEvent, &context).await;

    assert_eq!(context.events.load(Ordering::SeqCst), 1);

    Ok(())
}

#[tokio::test]
async fn should_not_find_command_handler_for_another_context() -> Result<(), Error> {
    let bus = CommandBusAdapter::builder()
        .register(ContextHandler)
        .build()?;

    let error = bus.send(GreetCommand, &()).await.unwrap_err().to_string();

    assert!(error.contains("Command handler not found"), "{error}");

    Ok(())
}

#[tokio::test]
async fn should_not_find_query_handler_for_another_context() -> Result<(), Error> {
    let bus = QueryBusAdapter::builder()
        .register(ContextHandler)
        .build()?;

    let error = bus.send(NameQuery, &()).await.unwrap_err().to_string();

    assert!(error.contains("Query handler not found"), "{error}");

    Ok(())
}

#[tokio::test]
async fn should_not_find_query_handler_for_arc_context() -> Result<(), Error> {
    let bus = QueryBusAdapter::builder()
        .register(ContextHandler)
        .build()?;

    let context = Arc::new(UserContext::new("Rita"));

    assert!(bus.send(NameQuery, &context).await.is_err());
    assert_eq!(bus.send(NameQuery, context.as_ref()).await?, "Rita");

    Ok(())
}

#[tokio::test]
async fn should_skip_event_handler_for_another_context() -> Result<(), Error> {
    let bus = EventBusAdapter::builder()
        .register(ContextHandler)
        .build()?;

    let context = Arc::new(UserContext::new("Kirill"));

    bus.send(SeenEvent, &()).await;
    bus.send(SeenEvent, &context).await;

    assert_eq!(context.events.load(Ordering::SeqCst), 0);

    bus.send(SeenEvent, context.as_ref()).await;

    assert_eq!(context.events.load(Ordering::SeqCst), 1);

    Ok(())
}
