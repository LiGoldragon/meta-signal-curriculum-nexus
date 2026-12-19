//! Under the datom feature, an input is read from the text a CLI is given,
//! and an output is written as the text a CLI prints.
#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Datomizable, Potential};
use meta_signal_curriculum_nexus::{
    ConfigurationRefusal, ConfigurationRevision, ConfigureRequest, ConfiguredState,
    CurrentConfiguration, FrontMatterKey, FrontMatterLines, FrontMatterRule, FrontMatterValue,
    Input, Output, Path, Readiness, Set, SettingName, StaleRevision,
};
use protos::{Protosizable, ReaderBudget, Textualizable};
use signal_curriculum_nexus::BranchName;

fn budget() -> Budget {
    Budget {
        remaining: 1_048_576,
        reader: ReaderBudget::try_from(1_048_576).expect("a constant reader budget"),
        depth: 0,
        maximum_depth: 1024,
    }
}

fn read_input(text: &str) -> Input {
    Potential::<Input>::from(text)
        .actualize(&mut budget())
        .expect("an input")
}

fn read_output(text: &str) -> Output {
    Potential::<Output>::from(text)
        .actualize(&mut budget())
        .expect("an output")
}

#[test]
fn an_unconditional_configure_is_read_from_its_text_and_written_back() {
    let text = "Configure.{ None PsycheRepository.«/p» }";
    let input = Input::Configure(ConfigureRequest {
        configuration_revision_option: None,
        set: Set::PsycheRepository(Path("/p".into())),
    });
    assert_eq!(read_input(text), input);
    let written = input.datomize(vec![]).protosize().textualize();
    assert_eq!(written, "Configure.{\n  None\n  PsycheRepository./p }");
    assert_eq!(read_input(&written), input);
}

#[test]
fn a_conditional_configure_and_a_cleared_roles_file_read_and_write_back() {
    for (text, input) in [
        (
            "Configure.{ Some.4 RolesFile.None }",
            Input::Configure(ConfigureRequest {
                configuration_revision_option: Some(ConfigurationRevision(4)),
                set: Set::RolesFile(None),
            }),
        ),
        (
            "Configure.{ None RolesFile.Some.«/roles» }",
            Input::Configure(ConfigureRequest {
                configuration_revision_option: None,
                set: Set::RolesFile(Some(Path("/roles".into()))),
            }),
        ),
        ("Observe", Input::Observe),
    ] {
        assert_eq!(read_input(text), input);
        let written = input.datomize(vec![]).protosize().textualize();
        assert_eq!(read_input(&written), input);
    }
}

#[test]
fn a_front_matter_rule_can_require_a_typed_edition() {
    let input = Input::Configure(ConfigureRequest {
        configuration_revision_option: Some(ConfigurationRevision(4)),
        set: Set::FrontMatter(vec![FrontMatterRule {
            front_matter_key: FrontMatterKey("edition".into()),
            front_matter_lines: FrontMatterLines::SingleLine,
            front_matter_value: FrontMatterValue::Edition,
        }]),
    });
    assert_eq!(
        read_input("Configure.{ Some.4 FrontMatter.[ { edition SingleLine Edition } ] }"),
        input
    );
    assert_eq!(
        read_input(&input.datomize(vec![]).protosize().textualize()),
        input
    );
}

#[test]
fn an_answer_is_written_as_text_and_read_back() {
    for output in [
        Output::Configured(ConfiguredState {
            set: Set::MindContext(Path("/m".into())),
            configuration_revision: ConfigurationRevision(1),
            readiness: Readiness::Awaiting(vec![
                SettingName::PsycheRepository,
                SettingName::FieldContext,
            ]),
        }),
        Output::Observed(CurrentConfiguration {
            configuration_revision: ConfigurationRevision(2),
            set_vector: vec![Set::RecordsDirectory(Path("/r".into()))],
            readiness: Readiness::Ready,
        }),
        Output::ConfigureRefused(ConfigurationRefusal::StaleRevision(StaleRevision {
            configuration_revision_option: Some(ConfigurationRevision(1)),
            configuration_revision: ConfigurationRevision(2),
        })),
        Output::ConfigureRefused(ConfigurationRefusal::StaleRevision(StaleRevision {
            configuration_revision_option: None,
            configuration_revision: ConfigurationRevision(2),
        })),
        Output::ConfigureRefused(ConfigurationRefusal::Unavailable),
    ] {
        let written = output.datomize(vec![]).protosize().textualize();
        assert_eq!(read_output(&written), output);
    }
}

#[test]
fn the_main_branch_is_one_typed_setting() {
    let set = Set::EditionMainBranch(BranchName("Trunk".into()));
    let input = Input::Configure(ConfigureRequest {
        configuration_revision_option: None,
        set: set.clone(),
    });
    assert_eq!(
        read_input("Configure.{ None EditionMainBranch.Trunk }"),
        input
    );
    assert_eq!(
        read_input(&input.datomize(vec![]).protosize().textualize()),
        input
    );

    let observed = read_output("Observed.{ 1 [ EditionMainBranch.Trunk ] Ready }");
    assert_eq!(
        observed,
        Output::Observed(CurrentConfiguration {
            configuration_revision: ConfigurationRevision(1),
            set_vector: vec![set],
            readiness: Readiness::Ready,
        })
    );
    assert_eq!(
        read_output("ConfigureRefused.InvalidEditionMainBranch.«Project default»"),
        Output::ConfigureRefused(ConfigurationRefusal::InvalidEditionMainBranch(BranchName(
            "Project default".into(),
        ))),
    );
}
