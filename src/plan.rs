use crate::data::{self, ORDER_COUNT, Order, get_order};

#[derive(Clone, Copy)]
pub struct Availability {
    available: u8,
    visits: u8,
}

impl Availability {
    pub fn is_day_available(&self, order: &Order, day: usize) -> bool {
        order.is_dump() || (self.available & (1 << day) != 0 && self.visit_count() < order.freq)
    }

    pub fn mark_day(&mut self, order: &Order, day: usize) {
        #[cfg(debug_assertions)]
        if !self.is_day_available(order, day) {
            panic!(
                "Tried to mark day {} for order {:?}, with availability {}",
                day, order, self.available
            );
        }

        self.available &= !(1 << day);
        self.visits |= 1 << day;

        #[cfg(debug_assertions)]
        if self.visit_count() > order.freq {
            panic!(
                "We visitited order {} {} times rather than {}!",
                order.id,
                self.visit_count(),
                order.freq
            );
        }

        if order.freq == 2 {
            let counterpart = match day {
                0 => 3,
                1 => 4,
                2 => panic!("We should not be marking wednesday for 2-day orders"),
                3 => 0,
                4 => 1,
                _ => panic!("Invalid day"),
            };

            self.available &= 1 << counterpart
        }
    }

    pub fn unmark_day(&mut self, order: &Order, day: u8) {
        self.available |= 1 << day;
        self.visits &= !(1 << day);

        if order.freq == 2 && self.visit_count() == 0 {
            self.available = Self::frequency_mask(order.freq);
        }
    }

    pub fn visit_count(&self) -> u8 {
        self.visits.count_ones() as u8
    }

    pub fn init(order: &Order) -> Self {
        Self {
            available: Self::frequency_mask(order.freq),
            visits: 0,
        }
    }

    pub fn make_availabilities() -> [Self; ORDER_COUNT] {
        let mut avail = [Default::default(); ORDER_COUNT];
        for idx in 0..ORDER_COUNT {
            avail[idx] = Self::init(get_order(idx))
        }
        avail
    }

    fn frequency_mask(freq: u8) -> u8 {
        match freq {
            2 => 0b00011011,
            3 => 0b00010101,
            _ => 0b00011111,
        }
    }
}

impl Default for Availability {
    fn default() -> Self {
        Self {
            available: 0b00011111,
            visits: 0,
        }
    }
}

pub struct Plan {}
