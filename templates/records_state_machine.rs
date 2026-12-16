//! A stateful, model-based test (docs/STATEFUL.md), with proptest-state-machine.
//!
//! Put it in a crate's `tests/`, with in `Cargo.toml`:
//!
//! ```toml
//! [dev-dependencies]
//! proptest = "1"
//! proptest-state-machine = "0.6"
//! ```
//!
//! It is complete and runs as it is, against the small `Store` below. To use it, delete `Store`,
//! make `init_test` build your real code, and make `apply` call it. Keep the model simple: it is
//! right because it is too small to be wrong.
//!
//! `PROPTEST_CASES=256 cargo test --test records_state_machine` sets how many sequences run.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use proptest::prelude::*;
use proptest::sample::Index;
use proptest_state_machine::{prop_state_machine, ReferenceStateMachine, StateMachineTest};

// ---- What both sides share ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Admin,
    Operator,
    Viewer,
}

/// One thing a user can do. `Index` picks one of the records that exist at that moment.
#[derive(Clone, Debug)]
pub enum Op {
    Add { who: Role, name: String },
    Rename { who: Role, which: Index, name: String },
    Delete { who: Role, which: Index },
    Undo { who: Role },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    NotAllowed,
    NameTaken,
    NoSuchRecord,
    NothingToUndo,
}

type Records = BTreeMap<u32, String>;

// ---- The code under test. Replace this with yours. ---------------------------------------------

#[derive(Default)]
pub struct Store {
    records: Records,
    next_id: u32,
    undo: Vec<Records>,
}

impl Store {
    fn may_write(who: Role) -> Result<(), Refused> {
        if who == Role::Viewer { Err(Refused::NotAllowed) } else { Ok(()) }
    }

    pub fn add(&mut self, who: Role, name: &str) -> Result<u32, Refused> {
        Self::may_write(who)?;
        if self.records.values().any(|n| n == name) {
            return Err(Refused::NameTaken);
        }
        self.undo.push(self.records.clone());
        self.next_id += 1;
        self.records.insert(self.next_id, name.to_owned());
        Ok(self.next_id)
    }

    pub fn rename(&mut self, who: Role, id: u32, name: &str) -> Result<(), Refused> {
        Self::may_write(who)?;
        if !self.records.contains_key(&id) {
            return Err(Refused::NoSuchRecord);
        }
        if self.records.iter().any(|(other, n)| *other != id && n == name) {
            return Err(Refused::NameTaken);
        }
        self.undo.push(self.records.clone());
        self.records.insert(id, name.to_owned());
        Ok(())
    }

    pub fn delete(&mut self, who: Role, id: u32) -> Result<(), Refused> {
        // To see the test work, plant a bug: change `Admin` to `Viewer` on the next line (so an
        // operator can delete). The test fails and shrinks to one step: an operator's Delete.
        if who != Role::Admin {
            return Err(Refused::NotAllowed);
        }
        if !self.records.contains_key(&id) {
            return Err(Refused::NoSuchRecord);
        }
        self.undo.push(self.records.clone());
        self.records.remove(&id);
        Ok(())
    }

    pub fn undo(&mut self, who: Role) -> Result<(), Refused> {
        Self::may_write(who)?;
        self.records = self.undo.pop().ok_or(Refused::NothingToUndo)?;
        Ok(())
    }

    pub fn read_all(&self) -> Records {
        self.records.clone()
    }
}

// ---- The model: the simplest thing that could be right -----------------------------------------

#[derive(Clone, Debug, Default)]
pub struct Model {
    records: Records,
    next_id: u32,
    history: Vec<Records>,
    /// What the last operation should have answered. The test compares the real answer with it.
    last: Option<Result<(), Refused>>,
}

impl Model {
    fn pick(&self, which: &Index) -> Option<u32> {
        let ids: Vec<u32> = self.records.keys().copied().collect();
        if ids.is_empty() { None } else { Some(ids[which.index(ids.len())]) }
    }

    fn answer(&self, op: &Op) -> Result<(), Refused> {
        let writer = |who: &Role| if *who == Role::Viewer { Err(Refused::NotAllowed) } else { Ok(()) };
        match op {
            Op::Add { who, name } => {
                writer(who)?;
                if self.records.values().any(|n| n == name) { Err(Refused::NameTaken) } else { Ok(()) }
            }
            Op::Rename { who, which, name } => {
                writer(who)?;
                let id = self.pick(which).ok_or(Refused::NoSuchRecord)?;
                if self.records.iter().any(|(o, n)| *o != id && n == name) { Err(Refused::NameTaken) } else { Ok(()) }
            }
            Op::Delete { who, which } => {
                if *who != Role::Admin {
                    return Err(Refused::NotAllowed);
                }
                self.pick(which).map(|_| ()).ok_or(Refused::NoSuchRecord)
            }
            Op::Undo { who } => {
                writer(who)?;
                if self.history.is_empty() { Err(Refused::NothingToUndo) } else { Ok(()) }
            }
        }
    }
}

fn role() -> impl Strategy<Value = Role> {
    prop_oneof![Just(Role::Admin), Just(Role::Operator), Just(Role::Viewer)]
}

/// Few names on purpose, so that "name taken" happens often.
fn name() -> impl Strategy<Value = String> {
    prop_oneof![Just("a"), Just("b"), Just("c"), Just("d")].prop_map(str::to_owned)
}

impl ReferenceStateMachine for Model {
    type State = Model;
    type Transition = Op;

    fn init_state() -> BoxedStrategy<Self::State> {
        Just(Model::default()).boxed()
    }

    fn transitions(_state: &Self::State) -> BoxedStrategy<Self::Transition> {
        prop_oneof![
            3 => (role(), name()).prop_map(|(who, name)| Op::Add { who, name }),
            2 => (role(), any::<Index>(), name()).prop_map(|(who, which, name)| Op::Rename { who, which, name }),
            2 => (role(), any::<Index>()).prop_map(|(who, which)| Op::Delete { who, which }),
            1 => role().prop_map(|who| Op::Undo { who }),
        ]
        .boxed()
    }

    fn apply(mut state: Self::State, op: &Self::Transition) -> Self::State {
        let answer = state.answer(op);
        if answer.is_ok() {
            match op {
                Op::Add { name, .. } => {
                    state.history.push(state.records.clone());
                    state.next_id += 1;
                    state.records.insert(state.next_id, name.clone());
                }
                Op::Rename { which, name, .. } => {
                    if let Some(id) = state.pick(which) {
                        state.history.push(state.records.clone());
                        state.records.insert(id, name.clone());
                    }
                }
                Op::Delete { which, .. } => {
                    if let Some(id) = state.pick(which) {
                        state.history.push(state.records.clone());
                        state.records.remove(&id);
                    }
                }
                Op::Undo { .. } => {
                    if let Some(before) = state.history.pop() {
                        state.records = before;
                    }
                }
            }
        }
        state.last = Some(answer);
        state
    }
}

// ---- The test: run each operation on the real code, compare with the model ---------------------

pub struct RecordsTest;

impl StateMachineTest for RecordsTest {
    type SystemUnderTest = Store;
    type Reference = Model;

    fn init_test(_model: &Model) -> Store {
        Store::default()
    }

    /// `model` is the model *after* this operation.
    fn apply(mut store: Store, model: &Model, op: Op) -> Store {
        let before = store.read_all();
        // The record an Index names is picked from what existed before the operation.
        let pick = |which: &Index| {
            let ids: Vec<u32> = before.keys().copied().collect();
            if ids.is_empty() { None } else { Some(ids[which.index(ids.len())]) }
        };
        let got = match &op {
            Op::Add { who, name } => store.add(*who, name).map(|_| ()),
            Op::Rename { who, which, name } => match pick(which) {
                // With no record to name, ask for one that cannot exist: the code must still refuse
                // a viewer for being a viewer, not for the missing record.
                Some(id) => store.rename(*who, id, name),
                None => store.rename(*who, u32::MAX, name),
            },
            Op::Delete { who, which } => match pick(which) {
                Some(id) => store.delete(*who, id),
                None => store.delete(*who, u32::MAX),
            },
            Op::Undo { who } => store.undo(*who),
        };

        // Invariant 1: the code accepts or refuses exactly when the model says, for the same reason.
        assert_eq!(Some(got), model.last, "the answer to {op:?}");
        // Invariant 2: a refused operation changed nothing.
        if got.is_err() {
            assert_eq!(store.read_all(), before, "{op:?} was refused but changed the records");
        }
        store
    }

    fn check_invariants(store: &Store, model: &Model) {
        let records = store.read_all();
        // Invariant 3: reading everything back gives what the model holds.
        assert_eq!(records, model.records);
        // Invariant 4: names are unique.
        let mut names: Vec<&String> = records.values().collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), records.len(), "two records share a name");
    }
}

prop_state_machine! {
    #[test]
    fn records_behave_like_the_model(sequential 1..30 => RecordsTest);
}
