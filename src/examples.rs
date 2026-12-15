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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_text_numbers_null() {
        let examples = parse_examples(
            "
            examples:
              - input: sample
                part1: 123
              - input: other
                part1: null
                part2: '004'
            ",
        )
        .unwrap();

        assert_eq!(examples[0].input, "sample");
        assert_eq!(examples[0].part1.as_deref(), Some("123"));
        assert_eq!(examples[0].part2, None);

        assert_eq!(examples[1].input, "other");
        assert_eq!(examples[1].part1, None);
        assert_eq!(examples[1].part2.as_deref(), Some("004"));
    }

    #[test]
    fn rejects_invalid_files() {
        for (yaml, expected_msg) in [
            ("examples: []", "examples.yaml must contain at least one example"),
            (
                "examples:\n  - input: first\n    part1: 123\n  - input: '  '\n    part1: 456",
                "example 2 input must not be blank",
            ),
            ("examples:\n  - input: sample", "example 1 must specify part1 or part2"),
            (
                "examples:\n  - input: sample\n    extra: 1",
                "could not parse examples.yaml: examples[0]: unknown field `extra`, expected one of `input`, `part1`, `part2` at line 3 column 5",
            ),
            (
                "not - yaml",
                "could not parse examples.yaml: invalid type: string \"not - yaml\", expected struct ExamplesFile",
            ),
        ] {
            if let Err(RunError::DataError(msg)) = parse_examples(yaml) {
                assert_eq!(msg, expected_msg, "invalid error message for {yaml:?}");
            } else {
                panic!("input should not parse: {yaml:?}");
            }
        }
    }
}
