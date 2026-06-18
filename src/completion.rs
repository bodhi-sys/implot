use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use rustyline::completion::{Completer, Pair};
use rustyline::Context;
use rustyline::Result;

pub struct ImplotCompleter {
    commands: Vec<String>,
}

impl ImplotCompleter {
    pub fn new() -> Self {
        let commands = vec![
            "plot".to_string(),
            "splot".to_string(),
            "set".to_string(),
            "unset".to_string(),
            "show".to_string(),
            "replot".to_string(),
            "title".to_string(),
            "xlabel".to_string(),
            "ylabel".to_string(),
            "zlabel".to_string(),
            "terminal".to_string(),
            "output".to_string(),
            "grid".to_string(),
            "border".to_string(),
            "style".to_string(),
            "data".to_string(),
            "samples".to_string(),
            "isosamples".to_string(),
            "key".to_string(),
            "autoscale".to_string(),
            "xrange".to_string(),
            "yrange".to_string(),
            "zrange".to_string(),
            "logscale".to_string(),
            "sin".to_string(),
            "cos".to_string(),
            "tan".to_string(),
            "exp".to_string(),
            "sqrt".to_string(),
            "log".to_string(),
            "abs".to_string(),
            "pngcairo".to_string(),
            "pdfcairo".to_string(),
            "svg".to_string(),
            "dumb".to_string(),
            "qt".to_string(),
            "x11".to_string(),
            "wxt".to_string(),
            ":help".to_string(),
            ":quit".to_string(),
            ":exit".to_string(),
            ":clear".to_string(),
            ":template".to_string(),
            ":export".to_string(),
            ":preview".to_string(),
            ":load".to_string(),
            ":save".to_string(),
            ":history".to_string(),
        ];
        Self { commands }
    }
}

impl Completer for ImplotCompleter {
    type Candidate = Pair;

    fn complete(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> Result<(usize, Vec<Pair>)> {
        let matcher = SkimMatcherV2::default();
        let (start, word) = line[..pos]
            .rsplit_once(char::is_whitespace)
            .map(|(left, right)| (left.len() + 1, right))
            .unwrap_or((0, &line[..pos]));

        let mut matches: Vec<(i64, String)> = self
            .commands
            .iter()
            .filter_map(|cmd| {
                matcher
                    .fuzzy_match(cmd, word)
                    .map(|score| (score, cmd.clone()))
            })
            .collect();

        matches.sort_by_key(|m| std::cmp::Reverse(m.0));

        let candidates = matches
            .into_iter()
            .map(|(_, cmd)| Pair {
                display: cmd.clone(),
                replacement: cmd,
            })
            .collect();

        Ok((start, candidates))
    }
}

impl Default for ImplotCompleter {
    fn default() -> Self {
        Self::new()
    }
}
