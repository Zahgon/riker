use std::sync::Arc;

use futures::{channel::mpsc::Sender, task::SpawnExt, SinkExt};

use crate::{
    actor::{MsgError, MsgResult},
    kernel::{
        mailbox::{AnyEnqueueError, AnySender, MailboxSchedule, MailboxSender},
        KernelMsg,
    },
    system::ActorSystem,
    AnyMessage, Envelope, Message,
};

#[derive(Clone)]
pub struct KernelRef {
    pub tx: Sender<KernelMsg>,
}

impl KernelRef {
    pub(crate) fn schedule(&self, sys: &ActorSystem) { panic!("STUB: not implemented") }

    pub(crate) fn restart(&self, sys: &ActorSystem) { panic!("STUB: not implemented") }

    pub(crate) fn terminate(&self, sys: &ActorSystem) { panic!("STUB: not implemented") }

    pub(crate) fn sys_init(&self, sys: &ActorSystem) { panic!("STUB: not implemented") }

    fn send(&self, msg: KernelMsg, sys: &ActorSystem) { panic!("STUB: not implemented") }
}

pub fn dispatch<Msg>(
    msg: Envelope<Msg>,
    mbox: &MailboxSender<Msg>,
    kernel: &KernelRef,
    sys: &ActorSystem,
) -> MsgResult<Envelope<Msg>>
where
    Msg: Message,
{ panic!("STUB: not implemented") }

pub fn dispatch_any(
    msg: &mut AnyMessage,
    sender: crate::actor::Sender,
    mbox: &Arc<dyn AnySender>,
    kernel: &KernelRef,
    sys: &ActorSystem,
) -> Result<(), AnyEnqueueError> { panic!("STUB: not implemented") }

unsafe impl Send for KernelRef {}
unsafe impl Sync for KernelRef {}
