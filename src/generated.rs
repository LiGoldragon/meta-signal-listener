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
pub enum Set {
    Backend(listener_library::Backend),
    RemoveBackend(listener_library::BackendName),
    Order(alloc::vec::Vec<listener_library::BackendName>),
    Delivery(listener_library::Delivery),
    RetranscriptionDelivery(listener_library::Delivery),
    Sequence(listener_library::Sequence),
    AudioKept(listener_library::Retention),
    TextKept(listener_library::Retention),
    AddTerm(listener_library::Term),
    RemoveTerm(listener_library::Term),
    Kilobits(listener_library::Kilobits),
    Source(listener_library::Source),
    HistoryLength(listener_library::HistoryLength),
    PasteProgram(listener_library::Program),
    CopyProgram(listener_library::Program),
    SecretProgram(listener_library::Program),
    AudioDirectory(listener_library::Directory),
    LiveDirectory(listener_library::Directory),
    Segmenting(listener_library::Segmenting),
    Stall(listener_library::Stall),
    Reopenings(listener_library::Reopenings),
    StartDeadline(listener_library::StartDeadline),
    DesktopDeadline(listener_library::DesktopDeadline),
    Budget(listener_library::TextBudget),
    RecordingSettings(listener_library::RecordingSettings),
    Wording(listener_library::Wording),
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
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for Set {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-1450654439103817253i64),
        &[
            <::listener_library::Backend as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::BackendName as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::BackendName as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Delivery as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Delivery as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Sequence as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Retention as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Retention as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Term as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Term as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Kilobits as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Source as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::HistoryLength as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Program as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Program as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Program as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Directory as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Directory as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Segmenting as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Stall as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Reopenings as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::StartDeadline as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::DesktopDeadline as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::TextBudget as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::RecordingSettings as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Wording as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-5012502960771514524i64),
        &[
            <Set as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Moment as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Text as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Greeting for Input {
    const GREETING: ::signal::ContractDigest = ::signal::Handshake::composed(
        <Input as ::signal::Contracted>::CONTRACT_DIGEST,
        &[<Output as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Output {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2339436825479176075i64),
        &[
            <Set as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Configuration as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::JobId as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::Configuration as ::signal::Contracted>::CONTRACT_DIGEST,
            <Set as ::signal::Contracted>::CONTRACT_DIGEST,
            <::listener_library::UnknownBackend as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
