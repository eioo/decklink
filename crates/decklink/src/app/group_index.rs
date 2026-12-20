//! Cached library grouping, counts and status availability.
//!
//! Building a group clones every target. The index keeps one unfiltered base
//! list per library revision and derives filtered views from it. This keeps the
//! toolbar's `Conflict` check and the status-rail count off the per-frame
//! grouping path.

use std::cell::RefCell;
use std::rc::Rc;

use crate::app::library_view::{
    LibraryFilter, LibraryGroup, LibrarySort, LibraryViewPreferences, all_groups, apply_view,
};
use crate::discovery::candidate::CandidateStatus;
use crate::discovery::duplicates::ShortcutMatchKind;
use crate::services::discovery::library::LibrarySnapshot;

struct CachedBase {
    revision: u64,
    groups: Rc<Vec<LibraryGroup>>,
    statuses: Vec<CandidateStatus>,
    count: usize,
}

struct CachedView {
    revision: u64,
    artwork_revision: u64,
    query: String,
    filter: LibraryFilter,
    sort: LibrarySort,
    missing_artwork: bool,
    needs_sync: bool,
    groups: Rc<Vec<LibraryGroup>>,
}

#[derive(Default)]
pub(super) struct GroupIndex {
    revision: u64,
    base: RefCell<Option<CachedBase>>,
    view: RefCell<Option<CachedView>>,
}

impl GroupIndex {
    /// Starts a new library revision. The next read rebuilds the base index.
    pub(super) fn library_changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        *self.base.borrow_mut() = None;
        *self.view.borrow_mut() = None;
    }

    pub(super) fn groups(
        &self,
        library: &LibrarySnapshot,
        preferences: LibraryViewPreferences,
        query: &str,
        artwork_revision: u64,
        has_artwork: impl Fn(&str) -> bool,
    ) -> Rc<Vec<LibraryGroup>> {
        self.ensure_base(library);
        let base = {
            let cache = self.base.borrow();
            cache
                .as_ref()
                .expect("base index is populated")
                .groups
                .clone()
        };

        {
            let cached = self.view.borrow();
            if let Some(cached) = cached.as_ref()
                && cached.revision == self.revision
                && cached.artwork_revision == artwork_revision
                && cached.query == query
                && cached.filter == preferences.filter
                && cached.sort == preferences.sort
                && cached.missing_artwork == preferences.missing_artwork
                && cached.needs_sync == preferences.needs_sync
            {
                return Rc::clone(&cached.groups);
            }
        }

        let mut groups = apply_view(&base, preferences, query);
        if preferences.missing_artwork {
            groups.retain(|group| !has_artwork(&group.target.id));
        }
        if preferences.needs_sync {
            groups.retain(|group| {
                library.shortcut_matches.iter().any(|matched| {
                    matched.candidate_id == group.target.id
                        && matched.kind == ShortcutMatchKind::Executable
                        && matched.needs_sync
                })
            });
        }
        let groups = Rc::new(groups);
        *self.view.borrow_mut() = Some(CachedView {
            revision: self.revision,
            artwork_revision,
            query: query.to_owned(),
            filter: preferences.filter,
            sort: preferences.sort,
            missing_artwork: preferences.missing_artwork,
            needs_sync: preferences.needs_sync,
            groups: Rc::clone(&groups),
        });
        groups
    }

    pub(super) fn filter_available(
        &self,
        library: &LibrarySnapshot,
        filter: LibraryFilter,
    ) -> bool {
        let Some(status) = filter_status(filter) else {
            return true;
        };
        self.ensure_base(library);
        let cache = self.base.borrow();
        cache
            .as_ref()
            .is_some_and(|base| base.statuses.contains(&status))
    }

    pub(super) fn total_group_count(&self, library: &LibrarySnapshot) -> usize {
        self.ensure_base(library);
        self.base.borrow().as_ref().map_or(0, |base| base.count)
    }

    fn ensure_base(&self, library: &LibrarySnapshot) {
        let current = self
            .base
            .borrow()
            .as_ref()
            .is_some_and(|cache| cache.revision == self.revision);
        if current {
            return;
        }
        let groups = Rc::new(all_groups(library));
        let statuses = groups.iter().map(|group| group.target.status).collect();
        let count = groups.len();
        *self.base.borrow_mut() = Some(CachedBase {
            revision: self.revision,
            groups,
            statuses,
            count,
        });
    }
}

fn filter_status(filter: LibraryFilter) -> Option<CandidateStatus> {
    match filter {
        LibraryFilter::All => None,
        LibraryFilter::New => Some(CandidateStatus::Discovered),
        LibraryFilter::InSteam => Some(CandidateStatus::InSteam),
        LibraryFilter::Conflict => Some(CandidateStatus::Conflict),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::app::library_view::LibraryViewPreferences;
    use crate::app::sample_library;

    fn preferences(missing_artwork: bool) -> LibraryViewPreferences {
        LibraryViewPreferences {
            filter: LibraryFilter::All,
            missing_artwork,
            ..Default::default()
        }
    }

    #[test]
    fn reports_counts_and_available_status_filters() {
        let library = sample_library();
        let index = GroupIndex::default();
        assert_eq!(index.total_group_count(&library), 12);
        assert!(index.filter_available(&library, LibraryFilter::Conflict));
        assert!(index.filter_available(&library, LibraryFilter::All));
        assert!(index.filter_available(&library, LibraryFilter::New));
    }

    #[test]
    fn a_new_revision_rebuilds_the_status_index() {
        let mut library = sample_library();
        for candidate in &mut library.candidates {
            if candidate.status == CandidateStatus::Conflict {
                candidate.status = CandidateStatus::InSteam;
            }
        }
        let index = GroupIndex::default();
        assert!(!index.filter_available(&library, LibraryFilter::Conflict));
    }

    #[test]
    fn missing_artwork_results_are_cached_per_artwork_revision() {
        let library = sample_library();
        let index = GroupIndex::default();
        let calls = Cell::new(0);
        let artwork = |_: &str| {
            calls.set(calls.get() + 1);
            false
        };

        let first = index.groups(&library, preferences(true), "", 0, artwork);
        let first_calls = calls.get();
        assert!(first_calls > 0);
        assert_eq!(first.len(), 12);

        let second = index.groups(&library, preferences(true), "", 0, artwork);
        assert_eq!(
            calls.get(),
            first_calls,
            "same revision must reuse the view"
        );
        assert!(Rc::ptr_eq(&first, &second));

        let _ = index.groups(&library, preferences(true), "", 1, artwork);
        assert!(
            calls.get() > first_calls,
            "a new artwork revision must rebuild the filtered view"
        );
    }
}
