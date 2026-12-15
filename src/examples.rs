use crate::RunError;
use serde::Deserialize;

#[derive(Debug)]
pub(crate) struct Example {
    pub(crate) input: String,
    pub(crate) part1: Option<String>,
    pub(crate) part2: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExamplesFile {
    examples: Vec<ExampleYaml>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExampleYaml {
    input: String,
    part1: Option<String>,
    part2: Option<String>,
}

pub(crate) fn parse_examples(yaml: &str) -> Result<Vec<Example>, RunError> {
    let ExamplesFile { examples } = serde_yaml::from_str::<ExamplesFile>(yaml)
        .map_err(|error| RunError::DataError(format!("could not parse examples.yaml: {error}")))?;
    let examples = examples
        .into_iter()
        .map(|example| Example {
            input: example.input,
            part1: example.part1,
            part2: example.part2,
        })
        .collect::<Vec<_>>();
    if examples.is_empty() {
        return Err(RunError::DataError(
            "examples.yaml must contain at least one example".to_owned(),
        ));
    }
    for (index, example) in examples.iter().enumerate() {
        if example.input.trim().is_empty() {
            return Err(RunError::DataError(format!(
                "example {} input must not be blank",
                index + 1
            )));
        }
        if example.part1.is_none() && example.part2.is_none() {
            return Err(RunError::DataError(format!(
                "example {} must specify part1 or part2",
                index + 1
            )));
        }
    }
    Ok(examples)
}
