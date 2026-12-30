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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RepeatCount(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MaxPhraseWords(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RepeatLimit {
    pub repeat_count: RepeatCount,
    pub max_phrase_words: MaxPhraseWords,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PauseSearch(pub listener_library::Seconds);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PauseLength(pub listener_library::Milliseconds);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct Loudness(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AudibleTime(pub listener_library::Milliseconds);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum AnswerFlaw {
    EmptyPiece,
    RepeatedPhrase,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct BrokenAnswer(pub alloc::vec::Vec<AnswerFlaw>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HearingRules {
    pub pause_search: PauseSearch,
    pub pause_length: PauseLength,
    pub loudness: Loudness,
    pub audible_time: AudibleTime,
    pub broken_answer: BrokenAnswer,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NoticeBytes(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HeldBytes(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct WaitingSound {
    pub notice_bytes: NoticeBytes,
    pub held_bytes: HeldBytes,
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
    SetRepeatLimit(core::option::Option<RepeatLimit>),
    ReadRepeatLimit,
    SetHearingRules(HearingRules),
    ReadHearingRules,
    SetWaitingSound(WaitingSound),
    ReadWaitingSound,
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
    RepeatLimitSet(core::option::Option<RepeatLimit>),
    RepeatLimitRead(core::option::Option<RepeatLimit>),
    HearingRulesSet(HearingRules),
    HearingRulesRead(HearingRules),
    WaitingSoundSet(WaitingSound),
    WaitingSoundRead(WaitingSound),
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
    fn set_repeat_limit(
        &self,
        repeat_limit_option: &core::option::Option<RepeatLimit>,
    ) -> core::result::Result<core::option::Option<RepeatLimit>, Output>;
    fn read_repeat_limit(
        &self,
    ) -> core::result::Result<core::option::Option<RepeatLimit>, Output>;
    fn set_hearing_rules(
        &self,
        hearing_rules: &HearingRules,
    ) -> core::result::Result<HearingRules, Output>;
    fn read_hearing_rules(&self) -> core::result::Result<HearingRules, Output>;
    fn set_waiting_sound(
        &self,
        waiting_sound: &WaitingSound,
    ) -> core::result::Result<WaitingSound, Output>;
    fn read_waiting_sound(&self) -> core::result::Result<WaitingSound, Output>;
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
            Input::SetRepeatLimit(carried) => {
                Answer::Once(
                    nexus
                        .set_repeat_limit(carried)
                        .map_or_else(|refusal| refusal, Output::RepeatLimitSet),
                )
            }
            Input::ReadRepeatLimit => {
                Answer::Once(
                    nexus
                        .read_repeat_limit()
                        .map_or_else(|refusal| refusal, Output::RepeatLimitRead),
                )
            }
            Input::SetHearingRules(carried) => {
                Answer::Once(
                    nexus
                        .set_hearing_rules(carried)
                        .map_or_else(|refusal| refusal, Output::HearingRulesSet),
                )
            }
            Input::ReadHearingRules => {
                Answer::Once(
                    nexus
                        .read_hearing_rules()
                        .map_or_else(|refusal| refusal, Output::HearingRulesRead),
                )
            }
            Input::SetWaitingSound(carried) => {
                Answer::Once(
                    nexus
                        .set_waiting_sound(carried)
                        .map_or_else(|refusal| refusal, Output::WaitingSoundSet),
                )
            }
            Input::ReadWaitingSound => {
                Answer::Once(
                    nexus
                        .read_waiting_sound()
                        .map_or_else(|refusal| refusal, Output::WaitingSoundRead),
                )
            }
        }
    }
}
#[rustfmt::skip]
pub const DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
    ::signal::ContractDigest(5728406980936899196i64),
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
