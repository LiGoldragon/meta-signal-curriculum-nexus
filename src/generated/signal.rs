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
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigurationRevision(pub i64);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct Path(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for Path {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum SettingName {
    PsycheRepository,
    MindContext,
    FieldContext,
    RefreshProgram,
    RecordsDirectory,
    RolesFile,
    FrontMatter,
    Kinds,
    LegacyHarnessVisibility,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Readiness {
    Awaiting(alloc::vec::Vec<SettingName>),
    Ready,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LegacyHarnessVisibility_Data {
    pub front_matter_key: FrontMatterKey,
    pub front_matter_word: FrontMatterWord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Set {
    PsycheRepository(Path),
    MindContext(Path),
    FieldContext(Path),
    RefreshProgram(Path),
    RecordsDirectory(Path),
    RolesFile(core::option::Option<Path>),
    FrontMatter(alloc::vec::Vec<FrontMatterRule>),
    Kinds(alloc::vec::Vec<KindDeclaration>),
    LegacyHarnessVisibility(LegacyHarnessVisibility_Data),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct KindDeclaration {
    pub module_kind: signal_curriculum_nexus::ModuleKind,
    pub placement: Placement,
    pub projection: Projection,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Placement {
    System,
    Prompt,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Projection {
    LegacyHarness,
    Never,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct FrontMatterRule {
    pub front_matter_key: FrontMatterKey,
    pub front_matter_lines: FrontMatterLines,
    pub front_matter_value: FrontMatterValue,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FrontMatterKey(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FrontMatterKey {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FrontMatterLines {
    SingleLine,
    Continued,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum FrontMatterValue {
    AnyValue,
    OneOf(alloc::vec::Vec<alloc::string::String>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
#[rkyv(derive(PartialEq, Eq, PartialOrd, Ord))]
pub struct FrontMatterWord(pub alloc::string::String);
#[cfg(feature = "datom")]
#[rustfmt::skip]
impl datom_codec::Keying for FrontMatterWord {
    fn as_word(&self) -> &str {
        datom_codec::Keying::as_word(&self.0)
    }
    fn from_word(word: &str) -> Self {
        Self(datom_codec::Keying::from_word(word))
    }
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfigureRequest {
    pub configuration_revision_option: core::option::Option<ConfigurationRevision>,
    pub set: Set,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ConfiguredState {
    pub set: Set,
    pub configuration_revision: ConfigurationRevision,
    pub readiness: Readiness,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct CurrentConfiguration {
    pub configuration_revision: ConfigurationRevision,
    pub set_vector: alloc::vec::Vec<Set>,
    pub readiness: Readiness,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct StaleRevision {
    pub configuration_revision_option: core::option::Option<ConfigurationRevision>,
    pub configuration_revision: ConfigurationRevision,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ConfigurationRefusal {
    StaleRevision(StaleRevision),
    Unavailable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Configure(ConfigureRequest),
    Observe,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Configured(ConfiguredState),
    Observed(CurrentConfiguration),
    ConfigureRefused(ConfigurationRefusal),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn configure(
        &self,
        configure_request: &ConfigureRequest,
    ) -> core::result::Result<ConfiguredState, Output>;
    fn observe(&self) -> core::result::Result<CurrentConfiguration, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Configure(carried) => {
                nexus
                    .configure(carried)
                    .map_or_else(|refusal| refusal, Output::Configured)
            }
            Input::Observe => {
                nexus.observe().map_or_else(|refusal| refusal, Output::Observed)
            }
        }
    }
}
#[rustfmt::skip]
impl ::signal::Contracted for ConfigurationRevision {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3087865628204004785i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Path {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-4222332888364356350i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for SettingName {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(1918998536629005650i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Readiness {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(8022227499757238547i64),
        &[<SettingName as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Set {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(2006162151906834397i64),
        &[
            <Path as ::signal::Contracted>::CONTRACT_DIGEST,
            <Path as ::signal::Contracted>::CONTRACT_DIGEST,
            <Path as ::signal::Contracted>::CONTRACT_DIGEST,
            <Path as ::signal::Contracted>::CONTRACT_DIGEST,
            <Path as ::signal::Contracted>::CONTRACT_DIGEST,
            <Path as ::signal::Contracted>::CONTRACT_DIGEST,
            <FrontMatterRule as ::signal::Contracted>::CONTRACT_DIGEST,
            <KindDeclaration as ::signal::Contracted>::CONTRACT_DIGEST,
            <FrontMatterKey as ::signal::Contracted>::CONTRACT_DIGEST,
            <FrontMatterWord as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for KindDeclaration {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-7800393537462611392i64),
        &[
            <::signal_curriculum_nexus::ModuleKind as ::signal::Contracted>::CONTRACT_DIGEST,
            <Placement as ::signal::Contracted>::CONTRACT_DIGEST,
            <Projection as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Placement {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(3480405117607439466i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Projection {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(277029544469868940i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FrontMatterRule {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-4623200608503702721i64),
        &[
            <FrontMatterKey as ::signal::Contracted>::CONTRACT_DIGEST,
            <FrontMatterLines as ::signal::Contracted>::CONTRACT_DIGEST,
            <FrontMatterValue as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FrontMatterKey {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-6387866494613402568i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FrontMatterLines {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-855591440882700780i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FrontMatterValue {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7004845296028712209i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for FrontMatterWord {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(7945207378806515545i64),
        &[],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ConfigureRequest {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(5004208001469663117i64),
        &[
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <Set as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ConfiguredState {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6884766048213800034i64),
        &[
            <Set as ::signal::Contracted>::CONTRACT_DIGEST,
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <Readiness as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for CurrentConfiguration {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(4027610825069315127i64),
        &[
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <Set as ::signal::Contracted>::CONTRACT_DIGEST,
            <Readiness as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for StaleRevision {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-2678854437944127335i64),
        &[
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
            <ConfigurationRevision as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for ConfigurationRefusal {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(-3151471495198173938i64),
        &[<StaleRevision as ::signal::Contracted>::CONTRACT_DIGEST],
    );
}
#[rustfmt::skip]
impl ::signal::Contracted for Input {
    const CONTRACT_DIGEST: ::signal::ContractDigest = ::signal::Handshake::composed(
        ::signal::ContractDigest(6504885778027073193i64),
        &[<ConfigureRequest as ::signal::Contracted>::CONTRACT_DIGEST],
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
        ::signal::ContractDigest(-1407634330494297591i64),
        &[
            <ConfiguredState as ::signal::Contracted>::CONTRACT_DIGEST,
            <CurrentConfiguration as ::signal::Contracted>::CONTRACT_DIGEST,
            <ConfigurationRefusal as ::signal::Contracted>::CONTRACT_DIGEST,
        ],
    );
}
