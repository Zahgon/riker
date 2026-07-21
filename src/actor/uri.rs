use std::{
    fmt,
    hash::{Hash, Hasher},
    sync::Arc,
};

pub struct ActorPath(Arc<str>);

impl ActorPath {
    pub fn new(path: &str) -> Self { panic!("STUB: not implemented") }
}

impl PartialEq for ActorPath {
    fn eq(&self, other: &ActorPath) -> bool { panic!("STUB: not implemented") }
}

impl PartialEq<str> for ActorPath {
    fn eq(&self, other: &str) -> bool { panic!("STUB: not implemented") }
}

impl Eq for ActorPath {}

impl Hash for ActorPath {
    fn hash<H: Hasher>(&self, state: &mut H) { panic!("STUB: not implemented") }
}

impl fmt::Display for ActorPath {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl fmt::Debug for ActorPath {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl Clone for ActorPath {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}

#[derive(Clone)]
pub struct ActorUri {
    pub name: Arc<str>,
    pub path: ActorPath,
    pub host: Arc<str>,
}

impl PartialEq for ActorUri {
    fn eq(&self, other: &ActorUri) -> bool { panic!("STUB: not implemented") }
}

impl Eq for ActorUri {}

impl Hash for ActorUri {
    fn hash<H: Hasher>(&self, state: &mut H) { panic!("STUB: not implemented") }
}

impl fmt::Display for ActorUri {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}

impl fmt::Debug for ActorUri {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { panic!("STUB: not implemented") }
}
