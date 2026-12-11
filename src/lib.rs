#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Session(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct InstanceId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Sequence(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CreationId {
    pub instance_id: InstanceId,
    pub sequence: Sequence,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PaneId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Pane {
    pub session: Session,
    pub pane_id: PaneId,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Root(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Name(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Value(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Variable {
    pub name: Name,
    pub value: Value,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Workspace {
    pub session: Session,
    pub root: Root,
    pub variable_vector: alloc::vec::Vec<Variable>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AgentName(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum AgentKind {
    Pi,
    Claude,
    Codex,
    Gemini,
    Cursor,
    Devin,
    Agy,
    Cline,
    Omp,
    Mastracode,
    Opencode,
    Copilot,
    Kimi,
    Kiro,
    Droid,
    Amp,
    Grok,
    Hermes,
    Kilo,
    Qodercli,
    Qwen,
    Maki,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Program(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Executable {
    Configured,
    Explicit(Program),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Command {
    pub agent_name: AgentName,
    pub agent_kind: AgentKind,
    pub executable: Executable,
    pub string_vector: alloc::vec::Vec<alloc::string::String>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Text(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Keys(pub alloc::vec::Vec<alloc::string::String>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Label(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct UserId(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PeerId(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Owner {
    Login(UserId),
    Peer(PeerId),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum State {
    Open,
    Busy,
    Idle,
    Dead,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Attempt {
    Settled,
    Uncertain,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Known {
    pub pane: Pane,
    pub label_option: core::option::Option<Label>,
    pub state: State,
    pub attempt: Attempt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Panes(pub alloc::vec::Vec<Known>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ErrorCode(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ExitStatus(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Message(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SocketPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Refusal {
    pub error_code: ErrorCode,
    pub exit_status_option: core::option::Option<ExitStatus>,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TransportRefusal {
    pub socket_path: SocketPath,
    pub message: Message,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MatrixRefusal(pub Message);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ObservedEffect {
    Done,
    Created(Pane),
    Listed(alloc::vec::Vec<Known>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum StorePhase {
    BeforeEmission,
    Observed(ObservedEffect),
    Uncertain,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StoreRefusal {
    pub matrix_refusal: MatrixRefusal,
    pub store_phase: StorePhase,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Outcome {
    Done,
    Created(Pane),
    Listed(alloc::vec::Vec<Known>),
    Refused(Refusal),
    Unknown(Pane),
    AttemptInProgress(Pane),
    Unavailable(TransportRefusal),
    Uncertain,
    StoreRefused(StoreRefusal),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Start_Data {
    pub pane: Pane,
    pub command: Command,
    pub label: Label,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Prompt_Data {
    pub pane: Pane,
    pub text: Text,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Press_Data {
    pub pane: Pane,
    pub keys: Keys,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Create(Workspace),
    Start(Start_Data),
    Prompt(Prompt_Data),
    Press(Press_Data),
    Close(Pane),
    List(Session),
    Subscribe(Session),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Created(Outcome),
    Started(Outcome),
    Prompted(Outcome),
    Pressed(Outcome),
    Closed(Outcome),
    Listed(Outcome),
    Subscribed(signal::Frame<Panes, Known>),
    SubscribeRefused(Outcome),
    Unobserved(nexus::Unobserved),
    UnboundPeer,
}
#[rustfmt::skip]
#[allow(clippy::large_enum_variant)]
pub enum Answer {
    Once(Output),
    Subscribed(signal::Stream<Panes, Known>),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn create(&self, workspace: &Workspace) -> core::result::Result<Outcome, Output>;
    fn start(&self, start: &Start_Data) -> core::result::Result<Outcome, Output>;
    fn prompt(&self, prompt: &Prompt_Data) -> core::result::Result<Outcome, Output>;
    fn press(&self, press: &Press_Data) -> core::result::Result<Outcome, Output>;
    fn close(&self, pane: &Pane) -> core::result::Result<Outcome, Output>;
    fn list(&self, session: &Session) -> core::result::Result<Outcome, Output>;
    fn subscribe(
        &self,
        session: &Session,
    ) -> core::result::Result<signal::Stream<Panes, Known>, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Answer {
        match self {
            Input::Create(carried) => {
                Answer::Once(
                    nexus.create(carried).map_or_else(|refusal| refusal, Output::Created),
                )
            }
            Input::Start(carried) => {
                Answer::Once(
                    nexus.start(carried).map_or_else(|refusal| refusal, Output::Started),
                )
            }
            Input::Prompt(carried) => {
                Answer::Once(
                    nexus
                        .prompt(carried)
                        .map_or_else(|refusal| refusal, Output::Prompted),
                )
            }
            Input::Press(carried) => {
                Answer::Once(
                    nexus.press(carried).map_or_else(|refusal| refusal, Output::Pressed),
                )
            }
            Input::Close(carried) => {
                Answer::Once(
                    nexus.close(carried).map_or_else(|refusal| refusal, Output::Closed),
                )
            }
            Input::List(carried) => {
                Answer::Once(
                    nexus.list(carried).map_or_else(|refusal| refusal, Output::Listed),
                )
            }
            Input::Subscribe(carried) => {
                nexus.subscribe(carried).map_or_else(Answer::Once, Answer::Subscribed)
            }
        }
    }
}

pub const ETHOS: &str = include_str!("../signal.ethos");

impl signal::Contracted for Input {
    const CONTRACT_SOURCE: &'static str = ETHOS;
}

/// A subscription's state follows each pane that moved: the Known given
/// replaces the pane's own, or is taken in when the pane is not yet held; a
/// Known whose state is Dead takes the pane out, so Dead is told once and no
/// later state holds it.
impl signal::Following for Panes {
    type Change = Known;

    fn after(panes: Self, moved: Known) -> Self {
        let Panes(mut known) = panes;
        let held = known.iter().position(|pane| pane.pane == moved.pane);
        match (&moved.state, held) {
            (State::Dead, Some(at)) => {
                known.remove(at);
            }
            (State::Dead, None) => {}
            (_, Some(at)) => known[at] = moved,
            (_, None) => known.push(moved),
        }
        Panes(known)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn failures_restore_as_root_outputs_without_an_operation_outcome() {
        use nexus::{Rejection, Unobserved};
        for output in [
            Output::Unobserved(Unobserved::Unsubmitted),
            Output::Unobserved(Unobserved::Rejected(Rejection::Unadmitted)),
            Output::Unobserved(Unobserved::Rejected(Rejection::Undecodable)),
            Output::Unobserved(Unobserved::Unanswered),
            Output::UnboundPeer,
        ] {
            let bytes = output.signalize().expect("archive the failure");
            let restored = Signal::<Output>::from(bytes.bytes().to_vec())
                .restore()
                .expect("validate and restore the failure");
            assert_eq!(restored, output);
        }
    }
    use super::{
        Attempt, ErrorCode, ExitStatus, Input, Known, Label, Message, Outcome, Output, Pane,
        PaneId, Panes, Refusal, Session, State,
    };
    use signal::{ByteViewable, Following, Frame, Restorable, Signal, Signalizable};

    fn pane(name: &str) -> Pane {
        Pane {
            session: Session("main".into()),
            pane_id: PaneId(name.into()),
        }
    }

    fn known(name: &str, state: State) -> Known {
        Known {
            pane: pane(name),
            label_option: Some(Label(name.into())),
            state,
            attempt: Attempt::Settled,
        }
    }

    fn unlabelled(name: &str, state: State, attempt: Attempt) -> Known {
        Known {
            pane: pane(name),
            label_option: None,
            state,
            attempt,
        }
    }

    #[test]
    fn public_query_and_response_restore_through_validated_signal() {
        let query = Input::Close(Pane {
            session: Session("main".into()),
            pane_id: PaneId("wQ:pT".into()),
        });
        let query_signal = query.signalize().expect("archive public query");
        let restored_query = Signal::<Input>::from(query_signal.bytes().to_vec())
            .restore()
            .expect("validate and restore public query");
        assert_eq!(restored_query, query);

        let response = Output::Closed(Outcome::Refused(Refusal {
            error_code: ErrorCode("pane_close_refused".into()),
            exit_status_option: Some(ExitStatus(17)),
            message: Message("pane stayed open".into()),
        }));
        let response_signal = response.signalize().expect("archive public response");
        let restored_response = Signal::<Output>::from(response_signal.bytes().to_vec())
            .restore()
            .expect("validate and restore public response");
        assert_eq!(restored_response, response);
    }

    #[test]
    fn a_moved_pane_replaces_the_one_held_whole() {
        let panes = Panes(vec![
            unlabelled("a", State::Open, Attempt::Uncertain),
            known("b", State::Idle),
        ]);
        let after = Panes::after(panes, known("a", State::Busy));
        assert_eq!(
            after,
            Panes(vec![known("a", State::Busy), known("b", State::Idle)])
        );
    }

    #[test]
    fn a_dead_pane_is_taken_out_once() {
        let panes = Panes(vec![known("a", State::Open), known("b", State::Idle)]);
        let after = Panes::after(panes, known("a", State::Dead));
        assert_eq!(after, Panes(vec![known("b", State::Idle)]));
        let again = Panes::after(after.clone(), known("a", State::Dead));
        assert_eq!(again, after);
    }

    #[test]
    fn a_pane_not_yet_held_is_taken_in_as_given() {
        let after = Panes::after(
            Panes(vec![known("a", State::Open)]),
            unlabelled("c", State::Open, Attempt::Uncertain),
        );
        assert_eq!(
            after,
            Panes(vec![
                known("a", State::Open),
                unlabelled("c", State::Open, Attempt::Uncertain),
            ])
        );
    }

    #[test]
    fn every_subscription_frame_restores_through_validated_signal() {
        for frame in [
            Frame::Opened(Panes(vec![known("a", State::Open)])),
            Frame::Changed(known("a", State::Dead)),
            Frame::Lagged(Panes(Vec::new())),
        ] {
            let output = Output::Subscribed(frame);
            let archived = output.signalize().expect("archive a subscription frame");
            let restored = Signal::<Output>::from(archived.bytes().to_vec())
                .restore()
                .expect("validate and restore a subscription frame");
            assert_eq!(restored, output);
        }
        let refused = Output::SubscribeRefused(Outcome::Unknown(pane("a")));
        let archived = refused.signalize().expect("archive a subscription refusal");
        let restored = Signal::<Output>::from(archived.bytes().to_vec())
            .restore()
            .expect("validate and restore a subscription refusal");
        assert_eq!(restored, refused);
    }
}
