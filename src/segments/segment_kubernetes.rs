use std::process::Command;
use std::string::String;
use crate::{Powerline, Segment};

pub fn segment_kubernetes(p: &mut Powerline) {
    let output = Command::new("kubectl")
    .arg("config")
    .arg("current-context")
    .output()
    .expect("Failed to execute kubectl command");

    let mut context = output.stdout;
    context.truncate(context.len()-1);

        p.segments.push(Segment::new(
            p.theme.kubernetes_bg,
            p.theme.kubernetes_fg,
            format!("{} {}", p.theme.kubernetes_char, String::from_utf8(context).unwrap())
        ));
}
