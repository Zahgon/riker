pub(crate) mod logger;
pub(crate) mod timer;

use std::fmt;

use crate::actor::BasicActorRef;

pub use self::timer::{BasicTimer, ScheduleId, Timer};

#[derive(Clone, Debug)]
pub enum SystemMsg {
    ActorInit,
    Command(SystemCmd),
    Event(SystemEvent),
    Failed(BasicActorRef),
}

unsafe impl Send for SystemMsg {}

#[derive(Clone, Debug)]
pub enum SystemCmd {
    Stop,
    Restart,
}

impl Into<SystemMsg> for SystemCmd {
    fn into(self) -> SystemMsg { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub enum SystemEvent {
    
    ActorCreated(ActorCreated),

    ActorRestarted(ActorRestarted),

    ActorTerminated(ActorTerminated),
}

impl Into<SystemMsg> for SystemEvent {
    fn into(self) -> SystemMsg { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub struct ActorCreated {
    pub actor: BasicActorRef,
}

#[derive(Clone, Debug)]
pub struct ActorRestarted {
    pub actor: BasicActorRef,
}

#[derive(Clone, Debug)]
pub struct ActorTerminated {
    pub actor: BasicActorRef,
}

impl Into<SystemEvent> for ActorCreated {
    fn into(self) -> SystemEvent { panic!("STUB: not implemented") }
}

impl Into<SystemEvent> for ActorRestarted {
    fn into(self) -> SystemEvent { panic!("STUB: not implemented") }
}

impl Into<SystemEvent> for ActorTerminated {
    fn into(self) -> SystemEvent { panic!("STUB: not implemented") }
}

impl Into<SystemMsg> for ActorCreated {
    fn into(self) -> SystemMsg { panic!("STUB: not implemented") }
}

impl Into<SystemMsg> for ActorRestarted {
    fn into(self) -> SystemMsg { panic!("STUB: not implemented") }
}

impl Into<SystemMsg> for ActorTerminated {
    fn into(self) -> SystemMsg { panic!("STUB: not implemented") }
}

#[derive(Clone, Debug)]
pub enum SystemEventType {
    ActorTerminated,
    ActorRestarted,
    ActorCreated,
}

pub enum SystemError {
    ModuleFailed(String),
    InvalidName(String),
}

impl fmt::Display for SystemError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl fmt::Debug for SystemError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}
use std::{
    ops::Deref,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use chrono::prelude::*;
use config::Config;
use futures::{
    channel::oneshot,
    executor::{ThreadPool, ThreadPoolBuilder},
    future::RemoteHandle,
    task::{SpawnError, SpawnExt},
    Future,
};

use uuid::Uuid;

use crate::{
    actor::{props::ActorFactory, *},
    kernel::provider::{create_root, Provider},
    load_config,
    system::logger::*,
    system::timer::*,
    validate::{validate_name, InvalidPath},
    AnyMessage, Message,
};
use slog::{debug, Logger};

pub struct ProtoSystem {
    id: Uuid,
    name: String,
    pub host: Arc<str>,
    config: Config,
    pub(crate) sys_settings: SystemSettings,
    started_at: DateTime<Utc>,
}

#[derive(Default)]
pub struct SystemBuilder {
    name: Option<String>,
    cfg: Option<Config>,
    log: Option<Logger>,
    exec: Option<ThreadPool>,
}

impl SystemBuilder {
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn create(self) -> Result<ActorSystem, SystemError> { panic!("STUB: not implemented") }

    pub fn name(self, name: &str) -> Self { panic!("STUB: not implemented") }

    pub fn cfg(self, cfg: Config) -> Self { panic!("STUB: not implemented") }

    pub fn exec(self, exec: ThreadPool) -> Self { panic!("STUB: not implemented") }

    pub fn log(self, log: Logger) -> Self { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub struct LoggingSystem {
    
    log: Logger,
    
    global_logger_guard: Option<GlobalLoggerGuard>,
}

impl LoggingSystem {
    pub(crate) fn new(log: Logger, global_logger_guard: Option<GlobalLoggerGuard>) -> Self { panic!("STUB: not implemented") }
}

impl Deref for LoggingSystem {
    type Target = Logger;

    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}

#[allow(dead_code)]
#[derive(Clone)]
pub struct ActorSystem {
    proto: Arc<ProtoSystem>,
    sys_actors: Option<SysActors>,
    log: LoggingSystem,
    debug: bool,
    pub exec: ThreadPool,
    pub timer: TimerRef,
    pub sys_channels: Option<SysChannels>,
    pub(crate) provider: Provider,
}

impl ActorSystem {
    
    pub fn new() -> Result<ActorSystem, SystemError> { panic!("STUB: not implemented") }

    pub fn with_name(name: &str) -> Result<ActorSystem, SystemError> { panic!("STUB: not implemented") }

    pub fn with_config(name: &str, cfg: Config) -> Result<ActorSystem, SystemError> { panic!("STUB: not implemented") }

    fn create(
        name: &str,
        exec: ThreadPool,
        log: LoggingSystem,
        cfg: Config,
    ) -> Result<ActorSystem, SystemError> { panic!("STUB: not implemented") }

    fn complete_start(&self) { panic!("STUB: not implemented") }

    pub fn start_date(&self) -> &DateTime<Utc> { panic!("STUB: not implemented") }

    pub fn uptime(&self) -> u64 { panic!("STUB: not implemented") }

    pub fn host(&self) -> Arc<str> { panic!("STUB: not implemented") }

    pub fn id(&self) -> Uuid { panic!("STUB: not implemented") }

    pub fn name(&self) -> String { panic!("STUB: not implemented") }

    pub fn print_tree(&self) { panic!("STUB: not implemented") }

    #[allow(dead_code)]
    fn root(&self) -> &BasicActorRef { panic!("STUB: not implemented") }

    pub fn user_root(&self) -> &BasicActorRef { panic!("STUB: not implemented") }

    pub fn sys_root(&self) -> &BasicActorRef { panic!("STUB: not implemented") }

    pub fn temp_root(&self) -> &BasicActorRef { panic!("STUB: not implemented") }

    pub fn sys_events(&self) -> &ActorRef<ChannelMsg<SystemEvent>> { panic!("STUB: not implemented") }

    pub fn dead_letters(&self) -> &ActorRef<DLChannelMsg> { panic!("STUB: not implemented") }

    pub fn publish_event(&self, evt: SystemEvent) { panic!("STUB: not implemented") }

    pub fn config(&self) -> &Config { panic!("STUB: not implemented") }

    pub(crate) fn sys_settings(&self) -> &SystemSettings { panic!("STUB: not implemented") }

    pub fn sys_actor_of_props<A>(
        &self,
        name: &str,
        props: BoxActorProd<A>,
    ) -> Result<ActorRef<A::Msg>, CreateError>
    where
        A: Actor,
    { panic!("STUB: not implemented") }

    pub fn sys_actor_of<A>(&self, name: &str) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        A: ActorFactory,
    { panic!("STUB: not implemented") }

    pub fn sys_actor_of_args<A, Args>(
        &self,
        name: &str,
        args: Args,
    ) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        Args: ActorArgs,
        A: ActorFactoryArgs<Args>,
    { panic!("STUB: not implemented") }

    #[inline]
    pub fn log(&self) -> LoggingSystem { panic!("STUB: not implemented") }

    pub fn shutdown(&self) -> Shutdown { panic!("STUB: not implemented") }
}

unsafe impl Send for ActorSystem {}
unsafe impl Sync for ActorSystem {}

impl ActorRefFactory for ActorSystem {
    fn actor_of_props<A>(
        &self,
        name: &str,
        props: BoxActorProd<A>,
    ) -> Result<ActorRef<A::Msg>, CreateError>
    where
        A: Actor,
    { panic!("STUB: not implemented") }

    fn actor_of<A>(&self, name: &str) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        A: ActorFactory,
    { panic!("STUB: not implemented") }

    fn actor_of_args<A, Args>(
        &self,
        name: &str,
        args: Args,
    ) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        Args: ActorArgs,
        A: ActorFactoryArgs<Args>,
    { panic!("STUB: not implemented") }

    fn stop(&self, actor: impl ActorReference) { panic!("STUB: not implemented") }
}

impl ActorRefFactory for &ActorSystem {
    fn actor_of_props<A>(
        &self,
        name: &str,
        props: BoxActorProd<A>,
    ) -> Result<ActorRef<A::Msg>, CreateError>
    where
        A: Actor,
    { panic!("STUB: not implemented") }

    fn actor_of<A>(&self, name: &str) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        A: ActorFactory,
    { panic!("STUB: not implemented") }

    fn actor_of_args<A, Args>(
        &self,
        name: &str,
        args: Args,
    ) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        Args: ActorArgs,
        A: ActorFactoryArgs<Args>,
    { panic!("STUB: not implemented") }

    fn stop(&self, actor: impl ActorReference) { panic!("STUB: not implemented") }
}

impl TmpActorRefFactory for ActorSystem {
    fn tmp_actor_of_props<A>(&self, props: BoxActorProd<A>) -> Result<ActorRef<A::Msg>, CreateError>
    where
        A: Actor,
    { panic!("STUB: not implemented") }

    fn tmp_actor_of<A>(&self) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        A: ActorFactory,
    { panic!("STUB: not implemented") }

    fn tmp_actor_of_args<A, Args>(
        &self,
        args: Args,
    ) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        Args: ActorArgs,
        A: ActorFactoryArgs<Args>,
    { panic!("STUB: not implemented") }
}

impl ActorSelectionFactory for ActorSystem {
    fn select(&self, path: &str) -> Result<ActorSelection, InvalidPath> { panic!("STUB: not implemented") }
}

pub trait Run {
    fn run<Fut>(&self, future: Fut) -> Result<RemoteHandle<<Fut as Future>::Output>, SpawnError>
    where
        Fut: Future + Send + 'static,
        <Fut as Future>::Output: Send;
}

impl Run for ActorSystem {
    fn run<Fut>(&self, future: Fut) -> Result<RemoteHandle<<Fut as Future>::Output>, SpawnError>
    where
        Fut: Future + Send + 'static,
        <Fut as Future>::Output: Send,
    { panic!("STUB: not implemented") }
}

impl fmt::Debug for ActorSystem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Timer for ActorSystem {
    fn schedule<T, M>(
        &self,
        initial_delay: Duration,
        interval: Duration,
        receiver: ActorRef<M>,
        sender: Sender,
        msg: T,
    ) -> ScheduleId
    where
        T: Message + Into<M>,
        M: Message,
    { panic!("STUB: not implemented") }

    fn schedule_once<T, M>(
        &self,
        delay: Duration,
        receiver: ActorRef<M>,
        sender: Sender,
        msg: T,
    ) -> ScheduleId
    where
        T: Message + Into<M>,
        M: Message,
    { panic!("STUB: not implemented") }

    fn schedule_at_time<T, M>(
        &self,
        time: DateTime<Utc>,
        receiver: ActorRef<M>,
        sender: Sender,
        msg: T,
    ) -> ScheduleId
    where
        T: Message + Into<M>,
        M: Message,
    { panic!("STUB: not implemented") }

    fn cancel_schedule(&self, id: Uuid) { panic!("STUB: not implemented") }
}

#[allow(unused)]
fn sys_actor_of_props<A>(
    prov: &Provider,
    sys: &ActorSystem,
    name: &str,
    props: BoxActorProd<A>,
) -> Result<ActorRef<A::Msg>, SystemError>
where
    A: Actor,
{ panic!("STUB: not implemented") }

fn sys_actor_of<A>(
    prov: &Provider,
    sys: &ActorSystem,
    name: &str,
) -> Result<ActorRef<<A as Actor>::Msg>, SystemError>
where
    A: ActorFactory,
{ panic!("STUB: not implemented") }

#[allow(dead_code)]
fn sys_actor_of_args<A, Args>(
    prov: &Provider,
    sys: &ActorSystem,
    name: &str,
    args: Args,
) -> Result<ActorRef<<A as Actor>::Msg>, SystemError>
where
    Args: ActorArgs,
    A: ActorFactoryArgs<Args>,
{ panic!("STUB: not implemented") }

fn sys_channels(prov: &Provider, sys: &ActorSystem) -> Result<SysChannels, SystemError> { panic!("STUB: not implemented") }

pub struct SystemSettings {
    pub msg_process_limit: u32,
}

impl<'a> From<&'a Config> for SystemSettings {
    fn from(config: &Config) -> Self { panic!("STUB: not implemented") }
}

struct ThreadPoolConfig {
    pool_size: usize,
    stack_size: usize,
}

impl<'a> From<&'a Config> for ThreadPoolConfig {
    fn from(config: &Config) -> Self { panic!("STUB: not implemented") }
}

fn default_exec(cfg: &Config) -> ThreadPool { panic!("STUB: not implemented") }

#[derive(Clone)]
pub struct SysActors {
    pub root: BasicActorRef,
    pub user: BasicActorRef,
    pub sysm: BasicActorRef,
    pub temp: BasicActorRef,
}

#[derive(Clone)]
pub struct SysChannels {
    pub sys_events: ActorRef<ChannelMsg<SystemEvent>>,
    pub dead_letters: ActorRef<DLChannelMsg>,
}

pub type Shutdown = oneshot::Receiver<()>;

#[derive(Clone)]
struct ShutdownActor {
    tx: Arc<Mutex<Option<oneshot::Sender<()>>>>,
}

impl ActorFactoryArgs<Arc<Mutex<Option<oneshot::Sender<()>>>>> for ShutdownActor {
    fn create_args(tx: Arc<Mutex<Option<oneshot::Sender<()>>>>) -> Self { panic!("STUB: not implemented") }
}

impl ShutdownActor {
    fn new(tx: Arc<Mutex<Option<oneshot::Sender<()>>>>) -> Self { panic!("STUB: not implemented") }
}

impl Actor for ShutdownActor {
    type Msg = SystemEvent;

    fn pre_start(&mut self, ctx: &Context<Self::Msg>) { panic!("STUB: not implemented") }

    fn sys_recv(
        &mut self,
        ctx: &Context<Self::Msg>,
        msg: SystemMsg,
        sender: Option<BasicActorRef>,
    ) { panic!("STUB: not implemented") }

    fn recv(&mut self, _: &Context<Self::Msg>, _: Self::Msg, _: Option<BasicActorRef>) { panic!("STUB: not implemented") }
}

impl Receive<ActorTerminated> for ShutdownActor {
    type Msg = SystemEvent;

    fn receive(
        &mut self,
        ctx: &Context<Self::Msg>,
        msg: ActorTerminated,
        _sender: Option<BasicActorRef>,
    ) { panic!("STUB: not implemented") }
}
