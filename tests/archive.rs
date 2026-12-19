//! Every input and output crosses the wire as an rkyv archive and is read
//! back whole.

use meta_signal_curriculum_nexus::{
    ConfigurationRefusal, ConfigurationRevision, ConfigureRequest, ConfiguredState,
    CurrentConfiguration, FrontMatterKey, FrontMatterLines, FrontMatterRule, FrontMatterValue,
    Input, Output, Path, Readiness, Set, SettingName, StaleRevision,
};
use signal_curriculum_nexus::BranchName;

fn path(text: &str) -> Path {
    Path(text.into())
}

fn sets() -> Vec<Set> {
    vec![
        Set::PsycheRepository(path("/psyche")),
        Set::MindContext(path("/mind")),
        Set::FieldContext(path("/field")),
        Set::RefreshProgram(path("/refresh")),
        Set::RecordsDirectory(path("/records")),
        Set::RolesFile(Some(path("/roles"))),
        Set::RolesFile(None),
        Set::FrontMatter(vec![FrontMatterRule {
            front_matter_key: FrontMatterKey("edition".into()),
            front_matter_lines: FrontMatterLines::SingleLine,
            front_matter_value: FrontMatterValue::Edition,
        }]),
        Set::EditionMainBranch(BranchName("Main".into())),
    ]
}

fn inputs() -> Vec<Input> {
    let unconditional = sets().into_iter().map(|set| {
        Input::Configure(ConfigureRequest {
            configuration_revision_option: None,
            set,
        })
    });
    let conditional = sets().into_iter().map(|set| {
        Input::Configure(ConfigureRequest {
            configuration_revision_option: Some(ConfigurationRevision(3)),
            set,
        })
    });
    unconditional
        .chain(conditional)
        .chain([Input::Observe])
        .collect()
}

fn readinesses() -> Vec<Readiness> {
    vec![
        Readiness::Ready,
        Readiness::Awaiting(vec![]),
        Readiness::Awaiting(vec![
            SettingName::PsycheRepository,
            SettingName::MindContext,
            SettingName::FieldContext,
            SettingName::RefreshProgram,
            SettingName::RecordsDirectory,
        ]),
        Readiness::Awaiting(vec![SettingName::RolesFile]),
        Readiness::Awaiting(vec![SettingName::EditionMainBranch]),
    ]
}

fn outputs() -> Vec<Output> {
    let configured = sets().into_iter().flat_map(|set| {
        readinesses().into_iter().map(move |readiness| {
            Output::Configured(ConfiguredState {
                set: set.clone(),
                configuration_revision: ConfigurationRevision(1),
                readiness,
            })
        })
    });
    let observed = readinesses().into_iter().flat_map(|readiness| {
        [vec![], sets()].into_iter().map(move |set_vector| {
            Output::Observed(CurrentConfiguration {
                configuration_revision: ConfigurationRevision(0),
                set_vector,
                readiness: readiness.clone(),
            })
        })
    });
    let refused = [
        ConfigurationRefusal::StaleRevision(StaleRevision {
            configuration_revision_option: Some(ConfigurationRevision(2)),
            configuration_revision: ConfigurationRevision(5),
        }),
        ConfigurationRefusal::StaleRevision(StaleRevision {
            configuration_revision_option: None,
            configuration_revision: ConfigurationRevision(5),
        }),
        ConfigurationRefusal::Unavailable,
    ]
    .into_iter()
    .map(Output::ConfigureRefused);
    configured.chain(observed).chain(refused).collect()
}

#[test]
fn every_input_reads_back_from_its_archive() {
    for input in inputs() {
        let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&input).expect("archive input");
        assert_eq!(
            rkyv::from_bytes::<Input, rkyv::rancor::Error>(&frame).expect("read input"),
            input
        );
    }
}

#[test]
fn every_output_reads_back_from_its_archive() {
    for output in outputs() {
        let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&output).expect("archive output");
        assert_eq!(
            rkyv::from_bytes::<Output, rkyv::rancor::Error>(&frame).expect("read output"),
            output
        );
    }
}

#[test]
fn the_cleared_roles_file_and_the_set_one_stay_apart() {
    let archive = |roles_file| {
        rkyv::to_bytes::<rkyv::rancor::Error>(&Input::Configure(ConfigureRequest {
            configuration_revision_option: None,
            set: Set::RolesFile(roles_file),
        }))
        .expect("archive input")
        .to_vec()
    };
    assert_ne!(archive(None), archive(Some(path("/roles"))));
}

#[test]
fn an_input_frame_is_not_read_as_an_output() {
    let frame = rkyv::to_bytes::<rkyv::rancor::Error>(&Input::Observe).expect("archive input");
    assert!(rkyv::from_bytes::<Output, rkyv::rancor::Error>(&frame).is_err());
}
