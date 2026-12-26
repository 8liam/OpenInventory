use std::path::PathBuf;

#[derive(Default)]
pub struct Options {
    pub out: PathBuf,
    pub measure: bool,
    only: Option<String>,
    share: Share,
}

/// Which of the pictures this process takes, when several share the work.
struct Share {
    number: usize,
    of: usize,
}

impl Default for Share {
    fn default() -> Self {
        Self { number: 1, of: 1 }
    }
}

impl Share {
    fn parse(value: &str) -> Option<Self> {
        let (number, of) = value.split_once('/')?;
        let (number, of) = (number.parse().ok()?, of.parse().ok()?);
        (1..=of).contains(&number).then_some(Self { number, of })
    }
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
                "--share" => {
                    options.share = Share::parse(&value)
                        .ok_or_else(|| format!("{value} is not a share like 1/4"))?;
                }
                _ => return Err(format!("unknown option {flag}")),
            }
        }
        if options.measure || !options.out.as_os_str().is_empty() {
            Ok(options)
        } else {
            Err("--out <folder> is required".to_owned())
        }
    }

    /// Dealt out in turn, because the pictures of one state take about the same time.
    pub fn takes(&self, index: usize) -> bool {
        index % self.share.of == self.share.number - 1
    }

    pub fn wants(&self, state: &str) -> bool {
        self.only
            .as_ref()
            .is_none_or(|only| only.split(',').any(|name| name == state))
    }
}
