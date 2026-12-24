
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionId(u64);

#[derive(Debug, Default)]
pub struct SessionIdGen(u64);

impl SessionIdGen {
    pub fn next_id(&mut self) -> SessionId {
        self.0 += 1;
        SessionId(self.0)
    }
}

