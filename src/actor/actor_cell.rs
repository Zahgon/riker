use std::{
    fmt,
    ops::Deref,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use chrono::prelude::*;
use dashmap::DashMap;
use futures::{future::RemoteHandle, task::SpawnError, Future};
use uuid::Uuid;

use crate::{
    actor::{props::ActorFactory, *},
    kernel::{
        kernel_ref::{dispatch, dispatch_any, KernelRef},
        mailbox::{AnyEnqueueError, AnySender, MailboxSender},
    },
    system::{
        timer::{Job, OnceJob, RepeatJob, ScheduleId, Timer},
        ActorSystem, Run, SystemCmd, SystemMsg,
    },
    validate::InvalidPath,
    AnyMessage, Envelope, Message,
};

#[derive(Clone)]
pub struct ActorCell {
    inner: Arc<ActorCellInner>,
}

#[derive(Clone)]
struct ActorCellInner {
    uri: ActorUri,
    parent: Option<BasicActorRef>,
    children: Children,
    is_remote: bool,
    is_terminating: Arc<AtomicBool>,
    is_restarting: Arc<AtomicBool>,
    status: Arc<AtomicUsize>,
    kernel: Option<KernelRef>,
    system: ActorSystem,
    mailbox: Arc<dyn AnySender>,
    sys_mailbox: MailboxSender<SystemMsg>,
}

impl ActorCell {
    
    pub(crate) fn new(
        uri: ActorUri,
        parent: Option<BasicActorRef>,
        system: &ActorSystem,
        mailbox: Arc<dyn AnySender>,
        sys_mailbox: MailboxSender<SystemMsg>,
    ) -> ActorCell { panic!("STUB: not implemented") }

    pub(crate) fn init(self, kernel: &KernelRef) -> ActorCell { panic!("STUB: not implemented") }

    pub(crate) fn kernel(&self) -> &KernelRef { panic!("STUB: not implemented") }

    pub(crate) fn myself(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    pub(crate) fn uri(&self) -> &ActorUri { panic!("STUB: not implemented") }

    pub(crate) fn parent(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    pub fn has_children(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn children<'a>(&'a self) -> Box<dyn Iterator<Item = BasicActorRef> + 'a> { panic!("STUB: not implemented") }

    pub(crate) fn user_root(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    pub(crate) fn is_root(&self) -> bool { panic!("STUB: not implemented") }

    pub fn is_user(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn send_any_msg(
        &self,
        msg: &mut AnyMessage,
        sender: crate::actor::Sender,
    ) -> Result<(), AnyEnqueueError> { panic!("STUB: not implemented") }

    pub(crate) fn send_sys_msg(&self, msg: Envelope<SystemMsg>) -> MsgResult<Envelope<SystemMsg>> { panic!("STUB: not implemented") }

    pub(crate) fn is_child(&self, actor: &BasicActorRef) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn stop(&self, actor: &BasicActorRef) { panic!("STUB: not implemented") }

    pub fn add_child(&self, actor: BasicActorRef) { panic!("STUB: not implemented") }

    pub fn remove_child(&self, actor: &BasicActorRef) { panic!("STUB: not implemented") }

    pub fn receive_cmd<A: Actor>(&self, cmd: SystemCmd, actor: &mut Option<A>) { panic!("STUB: not implemented") }

    pub fn terminate<A: Actor>(&self, actor: &mut Option<A>) { panic!("STUB: not implemented") }

    pub fn restart(&self) { panic!("STUB: not implemented") }

    pub fn death_watch<A: Actor>(&self, terminated: &BasicActorRef, actor: &mut Option<A>) { panic!("STUB: not implemented") }

    pub fn handle_failure(&self, failed: BasicActorRef, strategy: Strategy) { panic!("STUB: not implemented") }

    pub fn restart_child(&self, actor: &BasicActorRef) { panic!("STUB: not implemented") }

    pub fn escalate_failure(&self) { panic!("STUB: not implemented") }
}

impl<Msg: Message> From<ExtendedCell<Msg>> for ActorCell {
    fn from(cell: ExtendedCell<Msg>) -> Self { panic!("STUB: not implemented") }
}

impl fmt::Debug for ActorCell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl TmpActorRefFactory for ActorCell {
    fn tmp_actor_of_props<A: Actor>(
        &self,
        _props: BoxActorProd<A>,
    ) -> Result<ActorRef<A::Msg>, CreateError> { panic!("STUB: not implemented") }

    fn tmp_actor_of<A: ActorFactory>(&self) -> Result<ActorRef<<A as Actor>::Msg>, CreateError> { panic!("STUB: not implemented") }

    fn tmp_actor_of_args<A, Args>(
        &self,
        _args: Args,
    ) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        Args: ActorArgs,
        A: ActorFactoryArgs<Args>,
    { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub struct ExtendedCell<Msg: Message> {
    cell: ActorCell,
    mailbox: MailboxSender<Msg>,
}

impl<Msg> ExtendedCell<Msg>
where
    Msg: Message,
{
    pub(crate) fn new(
        uri: ActorUri,
        parent: Option<BasicActorRef>,
        system: &ActorSystem,
        any_mailbox: Arc<dyn AnySender>,
        sys_mailbox: MailboxSender<SystemMsg>,
        mailbox: MailboxSender<Msg>,
    ) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn init(self, kernel: &KernelRef) -> Self { panic!("STUB: not implemented") }

    pub fn myself(&self) -> ActorRef<Msg> { panic!("STUB: not implemented") }

    pub fn uri(&self) -> &ActorUri { panic!("STUB: not implemented") }

    pub fn parent(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    pub fn has_children(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn is_child(&self, actor: &BasicActorRef) -> bool { panic!("STUB: not implemented") }

    pub fn children<'a>(&'a self) -> Box<dyn Iterator<Item = BasicActorRef> + 'a> { panic!("STUB: not implemented") }

    pub fn user_root(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    pub fn is_root(&self) -> bool { panic!("STUB: not implemented") }

    pub fn is_user(&self) -> bool { panic!("STUB: not implemented") }

    pub(crate) fn send_msg(&self, msg: Envelope<Msg>) -> MsgResult<Envelope<Msg>> { panic!("STUB: not implemented") }

    pub(crate) fn send_sys_msg(&self, msg: Envelope<SystemMsg>) -> MsgResult<Envelope<SystemMsg>> { panic!("STUB: not implemented") }

    pub fn system(&self) -> &ActorSystem { panic!("STUB: not implemented") }

    pub(crate) fn handle_failure(&self, failed: BasicActorRef, strategy: Strategy) { panic!("STUB: not implemented") }

    pub(crate) fn receive_cmd<A: Actor>(&self, cmd: SystemCmd, actor: &mut Option<A>) { panic!("STUB: not implemented") }

    pub(crate) fn death_watch<A: Actor>(&self, terminated: &BasicActorRef, actor: &mut Option<A>) { panic!("STUB: not implemented") }
}

impl<Msg: Message> fmt::Debug for ExtendedCell<Msg> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

fn post_stop<A: Actor>(actor: &mut Option<A>) { panic!("STUB: not implemented") }

pub struct Context<Msg: Message> {
    pub myself: ActorRef<Msg>,
    pub system: ActorSystem,
    pub(crate) kernel: KernelRef,
}

impl<Msg> Context<Msg>
where
    Msg: Message,
{
    
    pub fn myself(&self) -> ActorRef<Msg> { panic!("STUB: not implemented") }
}

impl<Msg: Message> ActorRefFactory for Context<Msg> {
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

impl<Msg> ActorSelectionFactory for Context<Msg>
where
    Msg: Message,
{
    fn select(&self, path: &str) -> Result<ActorSelection, InvalidPath> { panic!("STUB: not implemented") }
}

impl<Msg> Run for Context<Msg>
where
    Msg: Message,
{
    fn run<Fut>(&self, future: Fut) -> Result<RemoteHandle<<Fut as Future>::Output>, SpawnError>
    where
        Fut: Future + Send + 'static,
        <Fut as Future>::Output: Send,
    { panic!("STUB: not implemented") }
}

impl<Msg> Timer for Context<Msg>
where
    Msg: Message,
{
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

#[derive(Clone)]
pub struct Children {
    actors: Arc<DashMap<String, BasicActorRef>>,
}

impl Children {
    pub fn new() -> Children { panic!("STUB: not implemented") }

    pub fn add(&self, actor: BasicActorRef) { panic!("STUB: not implemented") }

    pub fn remove(&self, actor: &BasicActorRef) { panic!("STUB: not implemented") }

    pub fn len(&self) -> usize { panic!("STUB: not implemented") }

    pub fn iter(&self) -> impl Iterator<Item = BasicActorRef> + '_ {
        self.actors.iter().map(|e| e.value().clone())
    }
}
