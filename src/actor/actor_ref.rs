use std::fmt;

use crate::{
    actor::{
        actor_cell::{ActorCell, ExtendedCell},
        props::{ActorArgs, ActorFactory, ActorFactoryArgs},
        Actor, ActorPath, ActorUri, BoxActorProd, CreateError,
    },
    kernel::mailbox::AnyEnqueueError,
    system::{ActorSystem, SystemMsg},
    AnyMessage, Envelope, Message,
};

pub trait ActorReference {
    
    fn name(&self) -> &str;

    fn uri(&self) -> &ActorUri;

    fn path(&self) -> &ActorPath;

    fn is_root(&self) -> bool;

    fn user_root(&self) -> BasicActorRef;

    fn parent(&self) -> BasicActorRef;

    fn has_children(&self) -> bool;

    fn is_child(&self, actor: &BasicActorRef) -> bool;

    fn children<'a>(&'a self) -> Box<dyn Iterator<Item = BasicActorRef> + 'a>;

    fn sys_tell(&self, msg: SystemMsg);
}

pub type BoxedTell<T> = Box<dyn Tell<T> + Send + 'static>;

pub trait Tell<T>: ActorReference + Send + 'static {
    fn tell(&self, msg: T, sender: Sender);
    fn box_clone(&self) -> BoxedTell<T>;
}

impl<T, M> Tell<T> for ActorRef<M>
where
    T: Message + Into<M>,
    M: Message,
{
    fn tell(&self, msg: T, sender: Sender) { panic!("STUB: not implemented") }

    fn box_clone(&self) -> BoxedTell<T> { panic!("STUB: not implemented") }
}

impl<T> ActorReference for BoxedTell<T>
where
    T: Message,
{
    
    fn name(&self) -> &str { panic!("STUB: not implemented") }

    fn uri(&self) -> &ActorUri { panic!("STUB: not implemented") }

    fn path(&self) -> &ActorPath { panic!("STUB: not implemented") }

    fn is_root(&self) -> bool { panic!("STUB: not implemented") }

    fn parent(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn user_root(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn has_children(&self) -> bool { panic!("STUB: not implemented") }

    fn is_child(&self, actor: &BasicActorRef) -> bool { panic!("STUB: not implemented") }

    fn children<'a>(&'a self) -> Box<dyn Iterator<Item = BasicActorRef> + 'a> { panic!("STUB: not implemented") }

    fn sys_tell(&self, msg: SystemMsg) { panic!("STUB: not implemented") }
}

impl<T> PartialEq for BoxedTell<T> {
    fn eq(&self, other: &BoxedTell<T>) -> bool { panic!("STUB: not implemented") }
}

impl<T> fmt::Debug for BoxedTell<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T> fmt::Display for BoxedTell<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<T: 'static> Clone for BoxedTell<T> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub struct BasicActorRef {
    pub cell: ActorCell,
}

impl BasicActorRef {
    
    pub fn new(cell: ActorCell) -> BasicActorRef { panic!("STUB: not implemented") }

    pub fn typed<Msg: Message>(&self, cell: ExtendedCell<Msg>) -> ActorRef<Msg> { panic!("STUB: not implemented") }

    pub(crate) fn sys_init(&self, sys: &ActorSystem) { panic!("STUB: not implemented") }

    pub fn try_tell<Msg>(
        &self,
        msg: Msg,
        sender: impl Into<Option<BasicActorRef>>,
    ) -> Result<(), AnyEnqueueError>
    where
        Msg: Message + Send,
    { panic!("STUB: not implemented") }

    pub fn try_tell_any(
        &self,
        msg: &mut AnyMessage,
        sender: impl Into<Option<BasicActorRef>>,
    ) -> Result<(), AnyEnqueueError> { panic!("STUB: not implemented") }
}

impl ActorReference for BasicActorRef {
    
    fn name(&self) -> &str { panic!("STUB: not implemented") }

    fn uri(&self) -> &ActorUri { panic!("STUB: not implemented") }

    fn path(&self) -> &ActorPath { panic!("STUB: not implemented") }

    fn is_root(&self) -> bool { panic!("STUB: not implemented") }

    fn parent(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn user_root(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn has_children(&self) -> bool { panic!("STUB: not implemented") }

    fn is_child(&self, actor: &BasicActorRef) -> bool { panic!("STUB: not implemented") }

    fn children<'a>(&'a self) -> Box<dyn Iterator<Item = BasicActorRef> + 'a> { panic!("STUB: not implemented") }

    fn sys_tell(&self, msg: SystemMsg) { panic!("STUB: not implemented") }
}

impl ActorReference for &BasicActorRef {
    
    fn name(&self) -> &str { panic!("STUB: not implemented") }

    fn uri(&self) -> &ActorUri { panic!("STUB: not implemented") }

    fn path(&self) -> &ActorPath { panic!("STUB: not implemented") }

    fn is_root(&self) -> bool { panic!("STUB: not implemented") }

    fn parent(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn user_root(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn has_children(&self) -> bool { panic!("STUB: not implemented") }

    fn is_child(&self, actor: &BasicActorRef) -> bool { panic!("STUB: not implemented") }

    fn children<'a>(&'a self) -> Box<dyn Iterator<Item = BasicActorRef> + 'a> { panic!("STUB: not implemented") }

    fn sys_tell(&self, msg: SystemMsg) { panic!("STUB: not implemented") }
}

impl fmt::Debug for BasicActorRef {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl fmt::Display for BasicActorRef {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl PartialEq for BasicActorRef {
    fn eq(&self, other: &BasicActorRef) -> bool { panic!("STUB: not implemented") }
}

impl<Msg> From<ActorRef<Msg>> for BasicActorRef
where
    Msg: Message,
{
    fn from(actor: ActorRef<Msg>) -> BasicActorRef { panic!("STUB: not implemented") }
}

impl<Msg> From<ActorRef<Msg>> for Option<BasicActorRef>
where
    Msg: Message,
{
    fn from(actor: ActorRef<Msg>) -> Option<BasicActorRef> { panic!("STUB: not implemented") }
}

pub type Sender = Option<BasicActorRef>;

#[derive(Clone)]
pub struct ActorRef<Msg: Message> {
    pub cell: ExtendedCell<Msg>,
}

impl<Msg: Message> ActorRef<Msg> {
    
    pub fn new(cell: ExtendedCell<Msg>) -> ActorRef<Msg> { panic!("STUB: not implemented") }

    pub fn send_msg(&self, msg: Msg, sender: impl Into<Option<BasicActorRef>>) { panic!("STUB: not implemented") }
}

impl<Msg: Message> ActorReference for ActorRef<Msg> {
    
    fn name(&self) -> &str { panic!("STUB: not implemented") }

    fn uri(&self) -> &ActorUri { panic!("STUB: not implemented") }

    fn path(&self) -> &ActorPath { panic!("STUB: not implemented") }

    fn is_root(&self) -> bool { panic!("STUB: not implemented") }

    fn parent(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn user_root(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn has_children(&self) -> bool { panic!("STUB: not implemented") }

    fn is_child(&self, actor: &BasicActorRef) -> bool { panic!("STUB: not implemented") }

    fn children<'a>(&'a self) -> Box<dyn Iterator<Item = BasicActorRef> + 'a> { panic!("STUB: not implemented") }

    fn sys_tell(&self, msg: SystemMsg) { panic!("STUB: not implemented") }
}

impl<Msg: Message> ActorReference for &ActorRef<Msg> {
    
    fn name(&self) -> &str { panic!("STUB: not implemented") }

    fn uri(&self) -> &ActorUri { panic!("STUB: not implemented") }

    fn path(&self) -> &ActorPath { panic!("STUB: not implemented") }

    fn is_root(&self) -> bool { panic!("STUB: not implemented") }

    fn parent(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn user_root(&self) -> BasicActorRef { panic!("STUB: not implemented") }

    fn has_children(&self) -> bool { panic!("STUB: not implemented") }

    fn is_child(&self, actor: &BasicActorRef) -> bool { panic!("STUB: not implemented") }

    fn children<'a>(&'a self) -> Box<dyn Iterator<Item = BasicActorRef> + 'a> { panic!("STUB: not implemented") }

    fn sys_tell(&self, msg: SystemMsg) { panic!("STUB: not implemented") }
}

impl<Msg: Message> fmt::Debug for ActorRef<Msg> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<Msg: Message> fmt::Display for ActorRef<Msg> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl<Msg: Message> PartialEq for ActorRef<Msg> {
    fn eq(&self, other: &ActorRef<Msg>) -> bool { panic!("STUB: not implemented") }
}

pub trait ActorRefFactory {
    fn actor_of_props<A>(
        &self,
        name: &str,
        props: BoxActorProd<A>,
    ) -> Result<ActorRef<A::Msg>, CreateError>
    where
        A: Actor;

    fn actor_of<A>(&self, name: &str) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        A: ActorFactory + Actor;

    fn actor_of_args<A, Args>(
        &self,
        name: &str,
        args: Args,
    ) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        Args: ActorArgs,
        A: ActorFactoryArgs<Args>;

    fn stop(&self, actor: impl ActorReference);
}

pub trait TmpActorRefFactory {
    fn tmp_actor_of_props<A>(
        &self,
        props: BoxActorProd<A>,
    ) -> Result<ActorRef<A::Msg>, CreateError>
    where
        A: Actor;

    fn tmp_actor_of<A>(&self) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        A: ActorFactory + Actor;

    fn tmp_actor_of_args<A, Args>(
        &self,
        args: Args,
    ) -> Result<ActorRef<<A as Actor>::Msg>, CreateError>
    where
        Args: ActorArgs,
        A: ActorFactoryArgs<Args>;
}
