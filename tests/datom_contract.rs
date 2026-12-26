//! The ordinary capsule-nexus contract reads and prints datom text, and refuses wrong shapes.

#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Composing, Datomizable, Path, Potential};
use protos::{Compactable, Protosizable, ReaderBudget};
use signal::Frame;
use signal_capsule_nexus::{
    Attempt, Input, Known, Label, Output, Owner, Pane, PaneId, Panes, PeerId, Session, State,
    UserId,
};

fn budget() -> Budget {
    Budget {
        remaining: 4096,
        reader: ReaderBudget::try_from(4096).expect("the reader budget is within range"),
        depth: 0,
        maximum_depth: 4096,
    }
}

fn read<T: Composing>(source: &str) -> Result<T, datom_codec::Error> {
    Potential::<T>::from(source).actualize(&mut budget())
}

fn print<T: Datomizable>(value: &T) -> String {
    value.datomize(Path::new()).protosize().compact()
}

fn round_trip<T: Composing + Datomizable + std::fmt::Debug + PartialEq>(source: &str) {
    let value = read::<T>(source).unwrap_or_else(|error| panic!("{source}: {error:?}"));
    assert_eq!(
        read::<T>(&print(&value)).expect("the printing reads back"),
        value,
        "{source}"
    );
}

#[test]
fn every_query_shape_round_trips() {
    round_trip::<Input>("Close.{ main wQ:pT }");
    round_trip::<Input>("List.main");
    round_trip::<Input>("Subscribe.main");
    round_trip::<Input>("Press.{ { main wQ:pT } [ Enter ] }");
    round_trip::<Input>("Prompt.{ { main wQ:pT } «hello world» }");
}

#[test]
fn a_response_round_trips() {
    round_trip::<Output>("Listed.AttemptInProgress.{ main wQ:pT }");
    round_trip::<Output>("SubscribeRefused.Unknown.{ main wQ:pT }");
    round_trip::<Output>("Unobserved.Unsubmitted");
    round_trip::<Output>("Unobserved.Rejection.Unadmitted");
    round_trip::<Output>("Unobserved.Rejection.Undecodable");
    round_trip::<Output>("Unobserved.Unanswered");
    round_trip::<Output>("UnboundPeer");
}

#[test]
fn a_subscription_reads_as_its_frames() {
    round_trip::<Output>("Subscribed.Opened.[]");
    round_trip::<Output>("Subscribed.Changed.{ { main wQ:pT } Some.designer Idle Settled }");
    round_trip::<Output>("Subscribed.Changed.{ { main wQ:pT } None Dead Uncertain }");
    round_trip::<Output>("Subscribed.Lagged.[]");
    let opened = Output::Subscribed(Frame::Opened(Panes(vec![Known {
        pane: Pane {
            session: Session("main".into()),
            pane_id: PaneId("wQ:pT".into()),
        },
        label_option: Some(Label("designer".into())),
        state: State::Busy,
        attempt: Attempt::Settled,
    }])));
    let printed = print(&opened);
    assert_eq!(
        read::<Output>(&printed).expect("the printing reads back"),
        opened
    );
}

#[test]
fn an_owner_is_a_login_or_a_peer() {
    round_trip::<Owner>("UserId.1000");
    round_trip::<Owner>("PeerId.flow");
    assert_eq!(
        read::<Owner>("UserId.1000").expect("a login reads"),
        Owner::UserId(UserId(1000))
    );
    assert_eq!(
        read::<Owner>("PeerId.flow").expect("a peer reads"),
        Owner::PeerId(PeerId("flow".into()))
    );
    assert!(read::<Owner>("Nobody.1000").is_err());
}

#[test]
fn a_store_refusal_reads_as_its_matrix_refusal_and_phase() {
    round_trip::<Output>("Listed.StoreRefusal.{ «store is closed» BeforeEmission }");
}

#[test]
fn wrong_shapes_and_unknown_variants_are_refused() {
    assert!(read::<Input>("Close.main").is_err());
    assert!(read::<Input>("Frobnicate.main").is_err());
    assert!(read::<Input>("Press.{ main }").is_err());
    assert!(read::<Output>("Subscribed.Changed.{ { main wQ:pT } None Sleeping Settled }").is_err());
    assert!(read::<Output>("Subscribed.Changed.{ { main wQ:pT } Idle }").is_err());
    assert!(read::<Output>("Changed.{ { main wQ:pT } Idle }").is_err());
    assert!(read::<Output>("Unobserved").is_err());
    assert!(read::<Output>("Unobserved.Rejected").is_err());
    assert!(read::<Output>("Unobserved.Rejection.Unknown").is_err());
    assert!(read::<Output>("UnboundPeer.foo").is_err());
}
