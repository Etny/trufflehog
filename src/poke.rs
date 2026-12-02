use crate::{
    data::{ORDER_COUNT, get_dist, get_order},
    solution::Solution,
};

pub enum Poked {
    Insert {
        idx: usize,
        when: usize,
        day: usize,
        path: usize,
    },
    Remove {
        when: usize,
        day: usize,
        path: usize,
    },
    MoveTo {
        path: usize,
        day: usize,
        from: usize,
        to: usize,
    },
    Empty,
}

impl Poked {
    pub fn delta_e(&self, sol: &Solution) -> i64 {
        // match self {
        //     Self::Insert {
        //         idx,
        //         when,
        //         day,
        //         path,
        //     } => {
        //         let mut delta = 0;
        //
        //         let before_idx = sol.paths[*path].routes[*day][*when];
        //         let before_order = get_order(before_idx);
        //         let order = get_order(*idx);
        //         if *when + 1 < sol.paths[*path].routes[*day].len() {
        //             let after_idx = sol.paths[*path].routes[*day][*when + 1];
        //             let after_order = get_order(after_idx);
        //             delta -= get_dist(before_order.location, after_order.location) as i64;
        //             delta += get_dist(order.location, after_order.location) as i64;
        //         }
        //
        //         delta += get_dist(before_order.location, order.location) as i64;
        //         delta += order.time as i64;
        //
        //         if sol.availability[*idx].visit_count() == order.freq - 1 {
        //             delta -= (order.time * order.freq as u16 * 3) as i64;
        //         }
        //
        //         delta
        //     }
        //     Self::Remove { when, day, path } => {
        //         let mut delta = 0;
        //
        //         let before_idx = sol.paths[*path].routes[*day][*when - 1];
        //         let remove_idx = sol.paths[*path].routes[*day][*when];
        //         let after_idx = sol.paths[*path].routes[*day][*when + 1];
        //
        //         let before_order = get_order(before_idx);
        //         let remove_order = get_order(remove_idx);
        //         let after_order = get_order(after_idx);
        //         delta -= get_dist(before_order.location, remove_order.location) as i64;
        //         delta -= get_dist(remove_order.location, after_order.location) as i64;
        //         delta += get_dist(before_order.location, after_order.location) as i64;
        //         delta -= remove_order.time as i64;
        //
        //         let order = get_order(remove_idx);
        //         if sol.availability[remove_idx].visit_count() == order.freq {
        //             delta += (order.time * order.freq as u16 * 3) as i64;
        //         }
        //
        //         delta
        //     }
        //     Self::MoveTo {
        //         path,
        //         day,
        //         from,
        //         to,
        //     } => {
        //         let mut delta = 0;
        //
        //         let from_before = get_order(sol.paths[*path].routes[*day][*from - 1]);
        //         let from_order = get_order(sol.paths[*path].routes[*day][*from]);
        //         let from_after = get_order(sol.paths[*path].routes[*day][*from + 1]);
        //
        //         let to_before = get_order(sol.paths[*path].routes[*day][*to - 1]);
        //         let to_after = get_order(sol.paths[*path].routes[*day][*to]);
        //
        //         delta -= get_dist(from_before.location, from_order.location) as i64;
        //         delta -= get_dist(from_order.location, from_after.location) as i64;
        //         delta += get_dist(from_before.location, from_after.location) as i64;
        //
        //         delta -= get_dist(to_before.location, to_after.location) as i64;
        //         delta += get_dist(to_before.location, from_order.location) as i64;
        //         delta += get_dist(from_order.location, to_after.location) as i64;
        //
        //         delta
        //     }
        //     Self::Empty => 0,
        // }
        0
    }

    pub fn apply(self, delta: i64, sol: &mut Solution) {
        sol.cost = (sol.cost as i64 + delta) as u64;
        // match self {
        //     Poked::Insert {
        //         idx,
        //         when,
        //         day,
        //         path,
        //     } => {
        //         sol.availability[idx].mark_day(get_order(idx), day);
        //         sol.paths[path].routes[day].insert(when, idx);
        //     }
        //     Poked::Remove { when, day, path } => {
        //         let idx = sol.paths[path].routes[day][when];
        //         sol.availability[idx].unmark_day(get_order(idx), day as u8);
        //         sol.paths[path].routes[day].remove(when);
        //     }
        //     Poked::MoveTo {
        //         path,
        //         day,
        //         from,
        //         to,
        //     } => {
        //         let idx = sol.paths[path].routes[day][from];
        //         sol.paths[path].routes[day].remove(from);
        //         sol.paths[path].routes[day].insert(to, idx);
        //     }
        //     Poked::Empty => {}
        // }
    }

    pub fn poke(sol: &Solution) -> Self {
        let rng = fastrand::f32();
        //
        // if rng <= 0.3 {
        //     let day: usize = fastrand::usize(0..5);
        //     let path: usize = fastrand::usize(0..2);
        //     let len = sol.paths[path].routes[day].len();
        //     let when: usize = 1 + fastrand::usize(0..=(len - 2));
        //     let mut idx: usize = fastrand::usize(0..ORDER_COUNT);
        //
        //     let mut tries = 0;
        //
        //     while tries < 100 && sol.availability[idx].is_day_available(get_order(idx), day) {
        //         idx = fastrand::usize(0..ORDER_COUNT);
        //         tries += 1;
        //     }
        //
        //     if tries >= 100 {
        //         return Self::Empty;
        //     }
        //
        //     Self::Insert {
        //         idx,
        //         when,
        //         day,
        //         path,
        //     }
        // } else if rng <= 0.85 {
        //     let day: usize = fastrand::usize(0..5);
        //     let path: usize = fastrand::usize(0..2);
        //     let len = sol.paths[path].routes[day].len();
        //     if len <= 3 {
        //         return Self::Empty;
        //     }
        //     let from: usize = 1 + fastrand::usize(0..(len - 2));
        //     let mut to: usize = 1 + fastrand::usize(0..(len - 2));
        //
        //     while from == to {
        //         to = 1 + fastrand::usize(0..(len - 2));
        //     }
        //
        //     Self::MoveTo {
        //         path,
        //         day,
        //         from,
        //         to,
        //     }
        // } else {
        //     let day: usize = fastrand::usize(0..5);
        //     let path: usize = fastrand::usize(0..2);
        //     let len = sol.paths[path].routes[day].len();
        //     if len <= 2 {
        //         return Self::Empty;
        //     }
        //     let when: usize = 1 + fastrand::usize(0..(len - 2));
        //
        //     Self::Remove { when, day, path }
        // }
        Self::Empty
    }
}
