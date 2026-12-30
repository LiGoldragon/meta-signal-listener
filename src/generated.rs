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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PieceLimit(pub core::option::Option<listener_library::Seconds>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LongNotice(pub core::option::Option<listener_library::Seconds>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SessionLength(pub core::option::Option<listener_library::Seconds>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Continuity {
    pub piece_limit: PieceLimit,
    pub long_notice: LongNotice,
    pub session_length: SessionLength,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Set {
    Backend(listener_library::Backend),
    RemoveBackend(listener_library::BackendName),
    Order(alloc::vec::Vec<listener_library::BackendName>),
    Delivery(listener_library::Delivery),
    RetranscriptionDelivery(listener_library::RetranscriptionDelivery),
    Sequence(listener_library::Sequence),
    AudioKept(listener_library::AudioKept),
    TextKept(listener_library::TextKept),
    Term(listener_library::Term),
    RemoveTerm(listener_library::Term),
    Kilobits(listener_library::Kilobits),
    Source(listener_library::Source),
    HistoryLength(listener_library::HistoryLength),
    AudioDirectory(listener_library::AudioDirectory),
    Stall(listener_library::Stall),
    StartDeadline(listener_library::StartDeadline),
    DesktopDeadline(listener_library::DesktopDeadline),
    RecordingSettings(listener_library::RecordingSettings),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Remember_Data {
    pub moment: listener_library::Moment,
    pub text: listener_library::Text,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Configure(Set),
    Configuration,
    Remember(Remember_Data),
    Subscribe,
    SetContinuity(Continuity),
    ReadContinuity,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Refused_Data {
    UnknownBackend(listener_library::UnknownBackend),
    InvalidValue,
    Unwritable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Configured(Set),
    Configuration(listener_library::Configuration),
    Remembered(listener_library::JobId),
    Subscribed(signal::Frame<listener_library::Configuration, Set>),
    ContinuitySet(Continuity),
    ContinuityRead(Continuity),
    Refused(Refused_Data),
}
#[rustfmt::skip]
#[allow(clippy::large_enum_variant)]
pub enum Answer {
    Once(Output),
    Subscribed(signal::Stream<listener_library::Configuration, Set>),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn configure(&self, set: &Set) -> core::result::Result<Set, Output>;
    fn configuration(
        &self,
    ) -> core::result::Result<listener_library::Configuration, Output>;
    fn remember(
        &self,
        remember: &Remember_Data,
    ) -> core::result::Result<listener_library::JobId, Output>;
    fn subscribe(
        &self,
    ) -> core::result::Result<
        signal::Stream<listener_library::Configuration, Set>,
        Output,
    >;
    fn set_continuity(
        &self,
        continuity: &Continuity,
    ) -> core::result::Result<Continuity, Output>;
    fn read_continuity(&self) -> core::result::Result<Continuity, Output>;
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
            Input::Configure(carried) => {
                Answer::Once(
                    nexus
                        .configure(carried)
                        .map_or_else(|refusal| refusal, Output::Configured),
                )
            }
            Input::Configuration => {
                Answer::Once(
                    nexus
                        .configuration()
                        .map_or_else(|refusal| refusal, Output::Configuration),
                )
            }
            Input::Remember(carried) => {
                Answer::Once(
                    nexus
                        .remember(carried)
                        .map_or_else(|refusal| refusal, Output::Remembered),
                )
            }
            Input::Subscribe => {
                nexus.subscribe().map_or_else(Answer::Once, Answer::Subscribed)
            }
            Input::SetContinuity(carried) => {
                Answer::Once(
                    nexus
                        .set_continuity(carried)
                        .map_or_else(|refusal| refusal, Output::ContinuitySet),
                )
            }
            Input::ReadContinuity => {
                Answer::Once(
                    nexus
                        .read_continuity()
                        .map_or_else(|refusal| refusal, Output::ContinuityRead),
                )
            }
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(-1165579097614471791i64),
    &[::listener_library::DIGEST],
);
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = DIGEST;
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = DIGEST;
}
