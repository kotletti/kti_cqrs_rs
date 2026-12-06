use std::{
    any::{Any, TypeId, type_name},
    collections::HashMap,
    sync::Arc,
};

use async_trait::async_trait;

use crate::{
    errors::error::Error,
    ports::{
        bus::event_bus_port::EventBusPort,
        event_port::EventPort,
        handler::event_handler_port::{EventHandler, EventHandlerPort},
    },
};

pub struct EventBusAdapter {
    handlers: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl EventBusAdapter {
    pub fn builder() -> EventBusBuilder {
        EventBusBuilder::default()
    }
}

#[derive(Default)]
pub struct EventBusBuilder {
    handlers: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
    duplicates: Vec<&'static str>,
}

impl EventBusBuilder {
    pub fn register<Event, Context, Handler>(mut self, handler: Handler) -> Self
    where
        Event: EventPort,
        Context: Send + Sync + 'static,
        Handler: EventHandlerPort<Event, Context> + 'static,
    {
        let type_id = TypeId::of::<Event>();
        let type_name = type_name::<Event>();

        let handler: EventHandler<Event, Context> = Arc::new(handler);

        if self.handlers.insert(type_id, Box::new(handler)).is_some() {
            self.duplicates.push(type_name);
        }

        self
    }

    pub fn build(self) -> Result<EventBusAdapter, Error> {
        if !self.duplicates.is_empty() {
            return Err(Error::from(format!(
                "Event handlers are registered more than once: {}",
                self.duplicates.join(", ")
            )));
        }

        Ok(EventBusAdapter {
            handlers: self.handlers,
        })
    }
}

#[async_trait]
impl EventBusPort for EventBusAdapter {
    async fn send<Event, Context>(&self, event: Event, context: &Context)
    where
        Event: EventPort,
        Context: Send + Sync + 'static,
    {
        let type_id = TypeId::of::<Event>();
        let type_name = type_name::<Event>();

        let Some(handler) = self
            .handlers
            .get(&type_id)
            .and_then(|h| h.downcast_ref::<EventHandler<Event, Context>>())
        else {
            eprintln!("Event handler not found: {type_name}");

            return;
        };

        if let Err(e) = handler.handle(event, context).await {
            eprintln!("{type_name}: {e}");
        }
    }
}
