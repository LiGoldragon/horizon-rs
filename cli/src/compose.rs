//! Deterministically materialize one HorizonDefinition from three typed inputs.

use std::process::ExitCode;

use datom_codec::Datomizable;
use horizon_lib::{
    ClusterDefinition, ClusterPath, Composing, CompositionCommand, ConfigurationPath,
    DatomDecoding, HardwareLibrary, HardwareLibraryPath, HorizonConfiguration,
};
use protos::{Compactable, Protosizable};

/// Each path in the composition request supplies a document of exactly one kind.
trait DocumentPath {
    type Document: DatomDecoding;
    const KIND: &'static str;
    fn path(&self) -> &str;

    fn read(&self) -> Result<Self::Document, ExitCode> {
        let text = std::fs::read_to_string(self.path()).map_err(|error| {
            eprintln!("error: read {} ({}): {error}", Self::KIND, self.path());
            ExitCode::from(2)
        })?;
        Self::Document::decode(&text).map_err(|error| {
            eprintln!("error: parse {} ({}): {error}", Self::KIND, self.path());
            ExitCode::FAILURE
        })
    }
}

macro_rules! document_paths {
    ($($path:ident => $document:ident),+ $(,)?) => {$(
        impl DocumentPath for $path {
            type Document = $document;
            const KIND: &'static str = stringify!($document);
            fn path(&self) -> &str { &self.0 }
        }
    )+};
}

document_paths! {
    ConfigurationPath => HorizonConfiguration,
    ClusterPath => ClusterDefinition,
    HardwareLibraryPath => HardwareLibrary,
}

fn main() -> ExitCode {
    let Some(request) = std::env::args().nth(1) else {
        eprintln!(
            "error: expected Compose.{{ configuration-path cluster-path hardware-library-path }}"
        );
        return ExitCode::from(2);
    };
    if std::env::args().nth(2).is_some() {
        eprintln!("error: horizon-compose accepts exactly one Datom request");
        return ExitCode::from(2);
    }
    let request = match CompositionCommand::decode(&request) {
        Ok(request) => request,
        Err(error) => {
            eprintln!("error: parse composition request: {error}");
            return ExitCode::from(2);
        }
    };
    let request = match request {
        CompositionCommand::Compose(request) => request,
        CompositionCommand::Added(_) => {
            eprintln!("error: horizon-compose acts on Compose alone");
            return ExitCode::from(2);
        }
    };
    let configuration = match request.configuration_path.read() {
        Ok(value) => value,
        Err(status) => return status,
    };
    let cluster = match request.cluster_path.read() {
        Ok(value) => value,
        Err(status) => return status,
    };
    let library = match request.hardware_library_path.read() {
        Ok(value) => value,
        Err(status) => return status,
    };
    match configuration.compose(cluster, library) {
        Ok(definition) => println!("{}", definition.datomize(vec![]).protosize().compact()),
        Err(error) => {
            eprintln!("error: compose HorizonDefinition: {error}");
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}
