mod generated;
pub use generated::*;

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
            Output::Unobserved(Unobserved::Rejection(Rejection::Unadmitted)),
            Output::Unobserved(Unobserved::Rejection(Rejection::Undecodable)),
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

        let response = Output::Closed(Outcome::Refusal(Refusal {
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
