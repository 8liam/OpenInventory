use std::path::PathBuf;

#[derive(Default)]
pub struct Options {
    pub out: PathBuf,
    pub measure: bool,
    only: Option<String>,
}

impl Options {
    pub fn parse(mut arguments: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self::default();
        while let Some(flag) = arguments.next() {
            if flag == "--measure" {
                options.measure = true;
                continue;
            }
            let value = arguments
                .next()
                .ok_or_else(|| format!("{flag} needs a value"))?;
            match flag.as_str() {
                "--out" => options.out = value.into(),
                "--only" => options.only = Some(value),
                _ => return Err(format!("unknown option {flag}")),
            }
        }
        if options.measure || !options.out.as_os_str().is_empty() {
            Ok(options)
        } else {
            Err("--out <folder> is required".to_owned())
        }
    }

    pub fn wants(&self, state: &str) -> bool {
        self.only
            .as_ref()
            .is_none_or(|only| only.split(',').any(|name| name == state))
    }
}
