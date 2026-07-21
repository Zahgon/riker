use dashmap::DashMap;
use slog::trace;

use std::sync::Arc;

use crate::system::LoggingSystem;
use crate::{
    actor::actor_cell::{ActorCell, ExtendedCell},
    actor::*,
    kernel::kernel,
    kernel::mailbox::mailbox,
    system::{ActorSystem, SysActors, SystemMsg},
    validate::validate_name,
};

#[derive(Clone)]
pub struct Provider {
    inner: Arc<ProviderInner>,
    log: LoggingSystem,
}

struct ProviderInner {
    paths: DashMap<ActorPath, ()>,
}

impl Provider {
    pub fn new(log: LoggingSystem) -> Self { panic!("STUB: not implemented") }

    pub fn create_actor<A>(
        &self,
        props: BoxActorProd<A>,
        name: &str,
        parent: &BasicActorRef,
        sys: &ActorSystem,
    ) -> Result<ActorRef<A::Msg>, CreateError>
    where
        A: Actor + 'static,
    { panic!("STUB: not implemented") }

    fn register(&self, path: &ActorPath) -> Result<(), CreateError> { panic!("STUB: not implemented") }

    pub fn unregister(&self, path: &ActorPath) { panic!("STUB: not implemented") }
}

pub fn create_root(sys: &ActorSystem) -> SysActors { panic!("STUB: not implemented") }

fn root(sys: &ActorSystem) -> BasicActorRef { panic!("STUB: not implemented") }

fn guardian(name: &str, path: &str, root: &BasicActorRef, sys: &ActorSystem) -> BasicActorRef { panic!("STUB: not implemented") }

struct Guardian {
    name: String,
    log: LoggingSystem,
}

impl ActorFactoryArgs<(String, LoggingSystem)> for Guardian {
    fn create_args((name, log): (String, LoggingSystem)) -> Self { panic!("STUB: not implemented") }
}

impl Actor for Guardian {
    type Msg = SystemMsg;

    fn recv(&mut self, _: &Context<Self::Msg>, _: Self::Msg, _: Option<BasicActorRef>) { panic!("STUB: not implemented") }

    fn post_stop(&mut self) { panic!("STUB: not implemented") }
}
