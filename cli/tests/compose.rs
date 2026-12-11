use std::process::Command;

use datom_codec::Datomizable;
use horizon_lib::*;
use protos::{Compactable, Protosizable};

fn text(value: &str) -> String {
    value.to_owned()
}

#[test]
fn composer_materializes_one_validated_definition_from_three_explicit_files() {
    let directory = std::env::temp_dir().join(format!("horizon-compose-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("temporary directory");
    let configuration_path = directory.join("configuration.datom");
    let cluster_path = directory.join("cluster-definition.datom");
    let configuration = HorizonConfiguration {
        generic_nodes: GenericNodes(Vec::new()),
        domain_configuration: DomainConfiguration {
            string: text("criome"),
            domain_name_vector: vec![DomainName(text("goldragon.criome.net"))],
        },
    };
    let cluster = ClusterDefinition {
        cluster_name: ClusterName(text("goldragon")),
        cluster_nodes: ClusterNodes(Vec::new()),
        generic_node_names: GenericNodeNames(Vec::new()),
        users: Users(Vec::new()),
        domains: Domains(Vec::new()),
        cluster_trust: ClusterTrust {
            magnitude: Magnitude::Max,
            cluster_trust_entry_vector: Vec::new(),
            node_trust_entry_vector: Vec::new(),
            user_trust_entry_vector: Vec::new(),
        },
    };
    std::fs::write(
        &configuration_path,
        configuration.datomize(vec![]).protosize().compact(),
    )
    .expect("configuration fixture");
    std::fs::write(
        &cluster_path,
        cluster.datomize(vec![]).protosize().compact(),
    )
    .expect("cluster fixture");

    let library_path = directory.join("library.datom");
    let hardware_library = HardwareLibrary {
        model_identity_vector: vec![],
        hardware_rule_vector: vec![],
    };
    std::fs::write(
        &library_path,
        hardware_library.datomize(vec![]).protosize().compact(),
    )
    .unwrap();
    let request = format!(
        "Compose.{{ {} {} {} }}",
        configuration_path.display(),
        cluster_path.display(),
        library_path.display()
    );
    let command = CompositionCommand::decode(request.as_ref()).expect("the command reads");
    assert_eq!(
        command.datomize(vec![]).protosize().compact(),
        request,
        "the three paths round trip in order"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_horizon-compose"))
        .arg(&request)
        .output()
        .expect("composer starts");
    std::fs::remove_dir_all(&directory).expect("temporary directory cleanup");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected = HorizonDefinition {
        hardware_library,
        horizon_configuration: configuration,
        cluster_definition: cluster,
    }
    .datomize(vec![])
    .protosize()
    .compact();
    assert_eq!(
        String::from_utf8(output.stdout).expect("utf8 output"),
        format!("{expected}\n")
    );
}

#[test]
fn composer_refuses_a_minted_command_before_reading_any_file() {
    let directory =
        std::env::temp_dir().join(format!("horizon-compose-minted-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("temporary directory");
    let configuration_path = directory.join("configuration.datom");
    let cluster_path = directory.join("cluster-definition.datom");
    let request = format!(
        "weaving.{{ {} {} {} }}",
        configuration_path.display(),
        cluster_path.display(),
        directory.join("library.datom").display()
    );
    let output = Command::new(env!("CARGO_BIN_EXE_horizon-compose"))
        .arg(&request)
        .output()
        .expect("composer starts");
    std::fs::remove_dir_all(&directory).expect("temporary directory cleanup");
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{error}");
    assert!(error.contains("parse composition request"), "{error}");
    assert!(!error.contains("HorizonConfiguration"), "{error}");
    assert!(output.stdout.is_empty());
}

#[test]
fn composer_refuses_a_typed_command_with_a_missing_library_file() {
    let directory = std::env::temp_dir().join(format!(
        "horizon-compose-missing-library-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).expect("temporary directory");
    let configuration_path = directory.join("configuration.datom");
    let cluster_path = directory.join("cluster-definition.datom");
    std::fs::write(&configuration_path, "{ [] { criome [] } }").expect("configuration fixture");
    std::fs::write(&cluster_path, "{ test [] [] [] [] { Max [] [] [] } }")
        .expect("cluster fixture");
    let request = format!(
        "Compose.{{ {} {} {} }}",
        configuration_path.display(),
        cluster_path.display(),
        directory.join("missing-library.datom").display()
    );
    let output = Command::new(env!("CARGO_BIN_EXE_horizon-compose"))
        .arg(&request)
        .output()
        .expect("composer starts");
    std::fs::remove_dir_all(&directory).expect("temporary directory cleanup");
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{error}");
    assert!(error.contains("read HardwareLibrary"), "{error}");
}
