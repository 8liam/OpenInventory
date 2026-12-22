use futures::channel::oneshot::{Sender, channel};
use oi_ui::platform::{LocalFuture, Request, RequestError};
use std::cell::RefCell;

pub type Answer = Result<String, RequestError>;

/// What happens to every request to one path.
#[derive(Clone)]
pub enum Rule {
    /// The server never sees it.
    Answer(Answer),
    /// It waits for [`Script::let_go`]. The server never sees it either.
    Hold,
    /// The server does what it says, and the connection drops before the answer arrives.
    LoseAnswer,
}

struct Held {
    request: Request,
    answer: Sender<Answer>,
}

/// Which requests get something else than the server's answer.
#[derive(Default)]
pub struct Script {
    rules: RefCell<Vec<(&'static str, Rule)>>,
    held: RefCell<Vec<Held>>,
}

fn is_to(request: &Request, path: &str) -> bool {
    request.path.split('?').next() == Some(path)
}

impl Script {
    pub fn set(&self, path: &'static str, rule: Rule) {
        self.clear(path);
        self.rules.borrow_mut().push((path, rule));
    }

    /// The server answers again.
    pub fn clear(&self, path: &str) {
        self.rules.borrow_mut().retain(|(known, _)| *known != path);
    }

    pub fn held(&self, path: &str) -> usize {
        let held = self.held.borrow();
        held.iter()
            .filter(|held| is_to(&held.request, path))
            .count()
    }

    /// How many of those nobody waits for any more.
    pub fn abandoned(&self, path: &str) -> usize {
        let held = self.held.borrow();
        let held = held.iter().filter(|held| is_to(&held.request, path));
        held.filter(|held| held.answer.is_canceled()).count()
    }

    /// Answers the request to `path` that has waited longest.
    pub fn let_go(&self, path: &str, answer: Answer) {
        let mut held = self.held.borrow_mut();
        let first = held.iter().position(|held| is_to(&held.request, path));
        let first = held.remove(first.unwrap());
        // Whoever asked may no longer want to know.
        let _ = first.answer.send(answer);
    }

    /// `None` when the server should answer.
    pub(super) fn answer(
        &self,
        request: &Request,
        server: impl Fn(Request) -> Answer,
    ) -> Option<LocalFuture<Answer>> {
        let rules = self.rules.borrow();
        let (_, rule) = rules.iter().find(|(path, _)| is_to(request, path))?;
        Some(match rule {
            Rule::Answer(answer) => Box::pin(std::future::ready(answer.clone())),
            Rule::Hold => {
                let (sender, answer) = channel();
                self.held.borrow_mut().push(Held {
                    request: request.clone(),
                    answer: sender,
                });
                Box::pin(async move { answer.await.unwrap() })
            }
            Rule::LoseAnswer => {
                server(request.clone()).unwrap();
                let lost = RequestError::Unreachable("The connection was lost".to_owned());
                Box::pin(std::future::ready(Err(lost)))
            }
        })
    }
}
