//! Completers for the names a shell cannot know: catalog entries and what
//! lum's config files hold. Each returns every name and the shell filters
//! them by what was typed; a config that cannot be read completes nothing.

use usage_rs::complete::{Candidate, CompleteCtx};

use crate::items::Group;

type Candidates = Vec<Candidate<'static>>;

pub(super) fn stations<P>(_: &P, _: &CompleteCtx<'_>) -> Candidates {
    crate::radio::stations::all()
        .iter()
        .map(|station| Candidate::described(station.code, station.name))
        .collect()
}

pub(super) fn configuration<P>(_: &P, _: &CompleteCtx<'_>) -> Candidates {
    items(Group::Configuration)
}

pub(super) fn setup<P>(_: &P, _: &CompleteCtx<'_>) -> Candidates {
    items(Group::Setup)
}

pub(super) fn vscode<P>(_: &P, _: &CompleteCtx<'_>) -> Candidates {
    items(Group::Vscode)
}

fn items(group: Group) -> Candidates {
    let items = group.items().into_iter();
    items
        .map(|item| Candidate::described(item.name(), item.description()))
        .collect()
}

pub(super) fn env_aliases<P>(_: &P, _: &CompleteCtx<'_>) -> Candidates {
    crate::env::catalog::ALIASES
        .iter()
        .map(|(alias, variable)| Candidate::described(*alias, *variable))
        .collect()
}

pub(super) fn identities<P>(_: &P, _: &CompleteCtx<'_>) -> Candidates {
    crate::git_id::config::load_config()
        .unwrap_or_default()
        .into_iter()
        .map(|identity| Candidate::described(identity.name, identity.email))
        .collect()
}
