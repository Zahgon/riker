use std::iter::Peekable;

use crate::{
    actor::{ActorReference, BasicActorRef, Sender},
    system::SystemMsg,
    validate::{validate_path, InvalidPath},
    Message,
};

#[derive(Debug)]
pub struct ActorSelection {
    anchor: BasicActorRef,
    
    path_vec: Vec<Selection>,
    path: String,
}

impl ActorSelection {
    pub fn new(
        anchor: BasicActorRef,
        
        path: String,
    ) -> Result<ActorSelection, InvalidPath> { panic!("STUB: not implemented") }

    pub fn try_tell<Msg>(&self, msg: Msg, sender: impl Into<Option<BasicActorRef>>)
    where
        Msg: Message,
    { panic!("STUB: not implemented") }

    pub fn sys_tell(&self, msg: SystemMsg, sender: impl Into<Option<BasicActorRef>>) { panic!("STUB: not implemented") }
}

#[derive(Debug)]
enum Selection {
    Parent,
    ChildName(String),
    AllChildren,
}

pub trait ActorSelectionFactory {
    fn select(&self, path: &str) -> Result<ActorSelection, InvalidPath>;
}
