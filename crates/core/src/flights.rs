//! Which windows have just come out of their icon on the bar, or gone back into it.
use crate::Rect;
use std::collections::HashMap;

/// A window at one look at the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub minimized: bool,
    pub monitor: isize,
    /// What is visible of it, on the desktop. Says nothing while it is minimised.
    pub place: Rect,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trip {
    pub win: isize,
    /// It opened or was brought back; otherwise it was closed or put away.
    pub out: bool,
    pub monitor: isize,
    pub place: Rect,
}

/// More than this at once is not one window opening but "show desktop", or a program that restores its session.
const MANY: usize = 3;

#[derive(Default)]
pub struct Flights {
    /// `None` for a window that is there but was never on the list, on another virtual desktop for example.
    known: HashMap<isize, Option<Seen>>,
    ready: bool,
}
impl Flights {
    /// Before the first look nothing is known, so nothing is news.
    pub fn is_ready(&self) -> bool {
        self.ready
    }
    /// Windows that are open somewhere out of sight: when they turn up they are not new.
    pub fn begin(&mut self, hidden: impl IntoIterator<Item = isize>) {
        self.known.extend(hidden.into_iter().map(|h| (h, None)));
    }
    /// It moved without anything else happening.
    pub fn moved(&mut self, win: isize, to: Rect) {
        if let Some(Some(s)) = self.known.get_mut(&win).filter(|s| s.is_some_and(|s| !s.minimized)) {
            s.place = to;
        }
    }
    /// Compare with the last look. `open` tells whether a window that left the list still exists and shows: then it is
    /// only on another virtual desktop.
    pub fn look(&mut self, now: &[(isize, Seen)], open: impl Fn(isize) -> bool) -> Vec<Trip> {
        let mut trips = vec![];
        self.known.retain(|win, was| {
            let stays = now.iter().any(|n| n.0 == *win) || open(*win);
            if let (false, Some(s)) = (stays, was.filter(|s| !s.minimized)) {
                trips.push(Trip { win: *win, out: false, monitor: s.monitor, place: s.place });
            }
            stays
        });
        for &(win, mut s) in now {
            let was = self.known.get(&win).copied();
            let trip = match was {
                None if !s.minimized => Some((true, s)),
                Some(Some(w)) if w.minimized && !s.minimized => Some((true, s)),
                Some(Some(w)) if !w.minimized && s.minimized => Some((false, w)),
                _ => None,
            };
            trips.extend(trip.map(|(out, s)| Trip { win, out, monitor: s.monitor, place: s.place }));
            if let (true, Some(Some(w))) = (s.minimized, was) {
                s.place = w.place;
            }
            self.known.insert(win, Some(s));
        }
        let news = std::mem::replace(&mut self.ready, true) && trips.len() <= MANY;
        trips.retain(|t| news && t.place.w > 1.0 && t.place.h > 1.0);
        trips
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rect;

    const A: Rect = Rect { x: 10.0, y: 20.0, w: 800.0, h: 600.0 };
    fn at(place: Rect) -> Seen {
        Seen { minimized: false, monitor: 1, place }
    }
    fn small() -> Seen {
        Seen { minimized: true, monitor: 1, place: rect(-32000.0, -32000.0, 160.0, 28.0) }
    }
    fn started(now: &[(isize, Seen)]) -> Flights {
        let mut f = Flights::default();
        assert!(!f.is_ready() && f.look(now, |_| false).is_empty() && f.is_ready());
        f
    }

    #[test]
    fn opening_and_closing() {
        let mut f = started(&[]);
        assert_eq!(f.look(&[(1, at(A))], |_| false), [Trip { win: 1, out: true, monitor: 1, place: A }]);
        assert_eq!(f.look(&[(1, at(A))], |_| false), []);
        assert_eq!(f.look(&[], |_| false), [Trip { win: 1, out: false, monitor: 1, place: A }]);
        assert_eq!(f.look(&[], |_| false), []);
    }
    #[test]
    fn putting_away_and_bringing_back() {
        let mut f = started(&[(1, at(A))]);
        // From where it was, not from where Windows parks it.
        assert_eq!(f.look(&[(1, small())], |_| true), [Trip { win: 1, out: false, monitor: 1, place: A }]);
        assert_eq!(f.look(&[(1, at(A))], |_| true), [Trip { win: 1, out: true, monitor: 1, place: A }]);
        // Closed while it was put away: there is nothing to see.
        f.look(&[(1, small())], |_| true);
        assert_eq!(f.look(&[], |_| false), []);
    }
    #[test]
    fn it_leaves_from_where_it_was_moved_to() {
        let b = rect(300.0, 40.0, 500.0, 400.0);
        let mut f = started(&[(1, at(A))]);
        f.moved(1, b);
        assert_eq!(f.look(&[], |_| false)[0].place, b);
    }
    #[test]
    fn another_desktop_is_neither_opening_nor_closing() {
        let mut f = Flights::default();
        f.begin([2]);
        f.look(&[(1, at(A))], |_| true);
        assert_eq!(f.look(&[(2, at(A))], |_| true), []);
        assert_eq!(f.look(&[(1, at(A))], |_| true), []);
    }
    #[test]
    fn many_at_once_stay_quiet() {
        let all: Vec<_> = (1..=4).map(|h| (h, at(A))).collect();
        let away: Vec<_> = (1..=4).map(|h| (h, small())).collect();
        let mut f = started(&all);
        assert_eq!(f.look(&away, |_| true), []);
        assert_eq!(f.look(&all, |_| true), []);
    }
}
