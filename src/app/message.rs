/// Everything the user or the system can trigger in the window.
#[derive(Clone, Debug)]
pub enum Message {
    Reload,
    Input(String),
    Add,
    Remove(String),
    PutBack(String),
    Restore(Vec<String>),
    Discard,
    Review,
    Cancel,
    Apply,
    Applied(Result<(), String>),
}
