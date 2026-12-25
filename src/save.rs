//! What's remembered between runs: settings, coins, what he owns, how he's feeling.
//! The overlay is the only one that writes this file. Levi's House reads it and sends
//! requests (`Cmd`) over WM_COPYDATA, so the two can never overwrite each other.

use crate::catalog::{self, Cat};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// his height in pixels at 100% scaling
    pub size: f32,
    pub energy: f32,
    pub mischief: f32,
    pub cling: f32,
    pub greed: f32,
    pub brave: f32,
    pub calm: bool,
    pub sound: f32,
    pub barks: bool,
    pub photos: bool,
    pub photo_minutes: f32,
    pub presents: bool,
    pub hide_fullscreen: bool,
    pub autostart: bool,
    pub thief: bool,
    pub quiet: bool,
    /// hours, 0..24
    pub quiet_from: f32,
    pub quiet_to: f32,
    pub birthday: Option<(u32, u32)>,
    pub smooth: bool,
    /// animals wander in, and he does what dogs do
    pub wild: bool,
    /// new versions come by themselves
    pub updates: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { size: 150.0, energy: 0.6, mischief: 0.5, cling: 0.6, greed: 0.8, brave: 0.4, calm: false, sound: 0.5, barks: true, photos: true, photo_minutes: 45.0, presents: true, hide_fullscreen: true, autostart: false, thief: false, quiet: false, quiet_from: 22.0, quiet_to: 8.0, birthday: None, smooth: true, wild: true, updates: true }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Needs {
    pub energy: f32,
    pub food: f32,
    pub fun: f32,
    pub love: f32,
    pub clean: f32,
}
impl Default for Needs {
    fn default() -> Self {
        Needs { energy: 0.85, food: 0.7, fun: 0.5, love: 0.6, clean: 0.9 }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Out {
    pub id: String,
    /// where on the floor, world units
    pub x: f32,
    pub z: f32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stat {
    Fetch,
    Catch,
    Pet,
    Eat,
    Trick,
    Photo,
    Dig,
    Tug,
    Bath,
    Course,
    Nap,
    Seek,
    Hunt,
}

/// Something he's caught, and the picture of him with it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Kill {
    pub id: String,
    pub day: String,
    /// minutes since midnight
    pub at: u32,
    pub pic: String,
}
pub fn kills() -> PathBuf {
    dir().join("kills")
}

/// One of the day's three small goals.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Goal {
    pub stat: Stat,
    pub need: u32,
    pub done: u32,
    pub coins: u32,
    pub paid: bool,
}
impl Goal {
    pub fn text(&self) -> String {
        let n = self.need;
        match self.stat {
            Stat::Fetch => format!("Play fetch {n} times"),
            Stat::Catch => format!("Get {n} mid-air catches"),
            Stat::Pet => format!("Give him {n} good pets"),
            Stat::Eat => format!("Feed him {n} things"),
            Stat::Trick => format!("Ask him for {n} tricks"),
            Stat::Photo if n == 1 => "Look at a photo he brings you".into(),
            Stat::Photo => format!("Look at {n} photos he brings"),
            Stat::Dig => format!("Let him dig up {n} things"),
            Stat::Tug => format!("Play {n} games of tug"),
            Stat::Bath => "Give him a bath".into(),
            Stat::Course => format!("Run the agility course {n} times"),
            Stat::Nap => "Let him have a proper nap".into(),
            Stat::Hunt => format!("Let him catch {n} animals"),
            Stat::Seek => format!("Find him {n} times at hide and seek"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Save {
    pub settings: Settings,
    pub coins: u32,
    pub owned: BTreeMap<String, u32>,
    pub out: Vec<Out>,
    /// outfit -> colour index
    pub wearing: BTreeMap<String, usize>,
    pub needs: Needs,
    pub bond: f32,
    /// trick -> how well he knows it, 0..1
    pub tricks: BTreeMap<String, f32>,
    pub finds: BTreeSet<String>,
    pub kills: Vec<Kill>,
    pub stats: BTreeMap<Stat, u32>,
    pub paid_milestones: BTreeSet<String>,
    pub fond: BTreeMap<String, f32>,
    /// things he's told you, and how often
    pub hints: BTreeMap<String, u32>,
    pub day: String,
    pub goals: Vec<Goal>,
    /// what today's repeat rewards have paid, so grinding one thing tails off
    pub today: BTreeMap<Stat, u32>,
    /// coins from playing today, goals and milestones aside
    pub played: u32,
    pub last_seen: u64,
    pub pos: Option<(f32, f32)>,
    pub parked: bool,
    /// peeking up from under the bottom of the screen
    pub peek: bool,
    pub best_course: Option<f32>,
    /// a line about what he's up to, for the House
    pub doing: String,
}
impl Default for Save {
    fn default() -> Self {
        let mut owned = BTreeMap::new();
        for (id, n) in [("old_soccer_ball", 1), ("tennis_ball", 1), ("collar", 1), ("kibble", 3), ("biscuit", 5)] {
            owned.insert(id.to_string(), n);
        }
        Save {
            settings: Settings::default(), coins: 25, owned, out: vec![], wearing: [("collar".to_string(), 0)].into(), needs: Needs::default(), bond: 0.05, tricks: BTreeMap::new(), finds: BTreeSet::new(), kills: vec![], stats: BTreeMap::new(), paid_milestones: BTreeSet::new(), hints: BTreeMap::new(), fond: [("old_soccer_ball".to_string(), 1.0)].into(), day: String::new(), goals: vec![], today: BTreeMap::new(), played: 0, last_seen: 0, pos: None, parked: false, peek: false, best_course: None, doing: String::new(),
        }
    }
}

/// For turning up each day.
pub const HELLO: u32 = 10;

/// What Levi's House (or a second copy of the exe) can ask for.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Cmd {
    Buy(String),
    /// put it on the desktop; true = it's in the hand, dragged out of the window
    TakeOut(String, bool),
    PutAway(String),
    PutAllAway,
    Wear(String, usize),
    TakeOff(String),
    Settings(Settings),
    Trick(String),
    Come,
    Place,
    Peek,
    Bath,
    Course,
    Seek,
    /// a hole in your screen
    Dig,
    /// his hair's been cut (true: and he'd like a shake)
    Hair(bool),
    PhotoNow,
    /// an animal wanders in: which one, or anything
    Stray(String),
    /// sent from the site to everybody: see link.rs
    Surprise(String, String),
    PhotoMode,
    /// back from hiding
    Show,
    /// where his toy box is on screen (left, top, right, bottom) and whose window that is
    Box([i32; 4], u32),
    Quit,
    /// he's in the window that asks about giving him away, so he can't be out here too
    Away,
    /// checks only
    Dev(String),
}

pub fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("LEVI_DATA") {
        return d.into();
    }
    if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("LeviScreen")
    } else {
        PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Library/Application Support/LeviScreen")
    }
}
pub fn path() -> PathBuf {
    dir().join("save.json")
}

impl Save {
    /// Loads the save; a damaged one is set aside, never overwritten.
    pub fn load() -> Save {
        let p = path();
        match std::fs::read(&p) {
            Ok(b) => match serde_json::from_slice(&b) {
                Ok(s) => s,
                Err(_) => {
                    let _ = std::fs::rename(&p, p.with_extension("damaged.json"));
                    std::fs::read(p.with_extension("bak.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
                }
            },
            Err(_) => Save::default(),
        }
    }

    pub fn store(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(dir())?;
        let (p, tmp) = (path(), dir().join("save.tmp"));
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        if p.exists() {
            let _ = std::fs::copy(&p, p.with_extension("bak.json"));
        }
        std::fs::rename(tmp, p)
    }

    pub fn has(&self, id: &str) -> u32 {
        self.owned.get(id).copied().unwrap_or(0)
    }

    /// Price right now: the Santa hat is free in December.
    pub fn price(&self, id: &str, month: u32) -> Option<u32> {
        let i = catalog::get(id)?;
        if i.cat == Cat::Find {
            return None;
        }
        Some(if id == "santa_hat" && month == 12 { 0 } else { i.price })
    }

    pub fn buy(&mut self, id: &str, month: u32) -> Result<(), &'static str> {
        let i = catalog::get(id).ok_or("No such thing")?;
        let price = self.price(id, month).ok_or("Not for sale")?;
        if i.cat != Cat::Food && self.has(id) > 0 {
            return Err("Already yours");
        }
        if self.coins < price {
            return Err("Not enough coins");
        }
        self.coins -= price;
        *self.owned.entry(id.into()).or_insert(0) += 1;
        Ok(())
    }

    /// Count something he did; returns the coins it earned.
    pub fn did(&mut self, stat: Stat, base: u32) -> u32 {
        *self.stats.entry(stat).or_insert(0) += 1;
        let times = self.today.entry(stat).or_insert(0);
        *times += 1;
        // a good session pays in full; after that it's for the love of it
        let mut pay = match *times {
            0..=8 => base,
            9..=20 => base.div_ceil(3),
            n => (n <= 60 && n % 8 == 0) as u32,
        };
        // his pockets are nearly empty by the end of a long day
        pay = match self.played {
            0..=69 => pay,
            70..=109 => pay.min(1),
            _ => 0,
        };
        self.played += pay;
        for g in &mut self.goals {
            if g.stat == stat && !g.paid {
                g.done += 1;
                if g.done >= g.need {
                    g.paid = true;
                    pay += g.coins;
                }
            }
        }
        let n = self.stats[&stat];
        for (at, coins) in [(25, 10), (100, 30), (400, 75), (1500, 200)] {
            if n >= at && self.paid_milestones.insert(format!("{stat:?}{at}")) {
                pay += coins;
            }
        }
        self.coins = self.coins.saturating_add(pay);
        pay
    }

    /// A new day: fresh goals and the hello bonus. Returns true if it is one.
    pub fn new_day(&mut self, day: &str, seed: u64, album: bool) -> bool {
        if self.day == day {
            return false;
        }
        self.day = day.into();
        self.today.clear();
        self.played = 0;
        let mut pool = vec![
            (Stat::Fetch, 10, 12), (Stat::Catch, 3, 14), (Stat::Pet, 5, 8), (Stat::Eat, 2, 10), (Stat::Trick, 5, 10), (Stat::Photo, 1, 8), (Stat::Dig, 2, 10), (Stat::Seek, 2, 12),
        ];
        if self.has("rope") > 0 {
            pool.push((Stat::Tug, 3, 12));
        }
        if self.has("kiddie_pool") > 0 {
            pool.push((Stat::Bath, 1, 12));
        }
        if self.has("agility_jump") > 0 {
            pool.push((Stat::Course, 3, 14));
        }
        if !album {
            pool.retain(|g| g.0 != Stat::Photo);
        }
        let mut s = seed | 1;
        self.goals = (0..3)
            .map(|_| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let (stat, need, coins) = pool.remove((s >> 33) as usize % pool.len());
                Goal { stat, need, done: 0, coins, paid: false }
            })
            .collect();
        true
    }

    pub fn bond_name(&self) -> &'static str {
        match self.bond {
            b if b < 0.12 => "Getting to know you",
            b if b < 0.3 => "Friends",
            b if b < 0.55 => "Good friends",
            b if b < 0.8 => "Best friends",
            _ => "Inseparable",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buying_costs_coins_and_never_goes_negative() {
        let mut s = Save { coins: 50, ..Default::default() };
        assert_eq!(s.buy("squeaky_ball", 6), Ok(()));
        assert_eq!((s.coins, s.has("squeaky_ball")), (5, 1));
        assert_eq!(s.buy("squeaky_ball", 6), Err("Already yours"));
        assert_eq!(s.buy("rope", 6), Err("Not enough coins"));
        assert_eq!(s.buy("find_sock", 6), Err("Not for sale"));
        assert_eq!(s.buy("biscuit", 6), Ok(()));
        assert_eq!((s.coins, s.has("biscuit")), (0, 6));
    }
    #[test]
    fn santa_hat_is_free_only_in_december() {
        let s = Save::default();
        assert_eq!(s.price("santa_hat", 12), Some(0));
        assert_eq!(s.price("santa_hat", 11), Some(90));
    }
    #[test]
    fn rewards_tail_off_and_reset_each_day() {
        let mut s = Save::default();
        s.new_day("a", 1, true);
        s.goals.clear();
        let first = s.did(Stat::Fetch, 2);
        for _ in 0..60 {
            s.did(Stat::Fetch, 2);
        }
        let late: u32 = (0..4).map(|_| s.did(Stat::Fetch, 2)).sum();
        assert_eq!((first, late), (2, 0));
        assert!(!s.new_day("a", 1, true) && s.new_day("b", 2, true));
        assert_eq!(s.goals.len(), 3);
        s.goals.clear();
        assert_eq!(s.did(Stat::Fetch, 2), 2);
    }
    #[test]
    fn goals_and_milestones_pay_once() {
        let mut s = Save { goals: vec![Goal { stat: Stat::Pet, need: 2, done: 0, coins: 15, paid: false }], ..Default::default() };
        assert_eq!([s.did(Stat::Pet, 3), s.did(Stat::Pet, 3), s.did(Stat::Pet, 3)], [3, 18, 3]);
        for _ in 0..21 {
            s.did(Stat::Pet, 3);
        }
        assert_eq!(s.did(Stat::Pet, 3), 10);
    }
    /// Plays out days of three sorts of owner and checks how long things take to afford.
    /// (count of each thing done a day, food bought a day)
    #[test]
    fn the_shop_takes_a_while_but_not_forever() {
        use Stat::*;
        let sorts: [(&str, &[(Stat, u32, u32)], u32); 3] = [
            ("casual", &[(Fetch, 6, 2), (Pet, 4, 1), (Dig, 1, 3), (Eat, 2, 1)], 10),
            ("regular", &[(Fetch, 15, 2), (Catch, 4, 2), (Pet, 8, 1), (Dig, 2, 3), (Eat, 3, 1), (Trick, 6, 1), (Tug, 3, 2), (Photo, 1, 3)], 16),
            ("glued to it", &[(Fetch, 200, 3), (Catch, 60, 2), (Pet, 200, 1), (Dig, 6, 5), (Eat, 6, 1), (Trick, 100, 1), (Tug, 60, 3), (Photo, 4, 3), (Seek, 30, 4), (Course, 40, 4)], 30),
        ];
        let toys: Vec<u32> = catalog::ITEMS.iter().filter(|i| !matches!(i.cat, Cat::Find | Cat::Food)).map(|i| i.price).collect();
        let (all, top) = (toys.iter().sum::<u32>(), *toys.iter().max().unwrap());
        let mut a_day = vec![];
        for (name, does, food) in sorts {
            let mut s = Save::default();
            let mut net = vec![];
            for d in 0..60u64 {
                s.new_day(&d.to_string(), d * 77 + 5, true);
                s.coins += HELLO;
                for &(st, n, pay) in does {
                    for _ in 0..n {
                        s.did(st, pay);
                    }
                }
                s.coins = s.coins.saturating_sub(food);
                net.push(s.coins);
            }
            let per = (net[59] - net[0]) as f32 / 59.0;
            #[rustfmt::skip]
            println!("{name}: day one {}, a week {}, then {per:.0} a day; top thing in {:.0} days, all {all} in {:.0}", net[0], net[6], top as f32 / per, all as f32 / per);
            a_day.push(per);
        }
        // something new on the first day, the best thing in weeks, and grinding hardly helps
        assert!(top as f32 / a_day[1] > 14.0 && (top as f32) / a_day[1] < 35.0);
        // every toy in a few months; a typical outfit every couple of days; the lot in most of a year
        let mut clothes: Vec<u32> = catalog::of(Cat::Wear).map(|i| i.price).collect();
        clothes.sort();
        let toys = (all - clothes.iter().sum::<u32>()) as f32 / a_day[1];
        assert!(toys > 90.0 && toys < 200.0, "toys {toys}");
        let typical = clothes[clothes.len() / 2] as f32 / a_day[1];
        assert!(typical > 1.0 && typical < 4.0, "an outfit {typical}");
        assert!(all as f32 / a_day[1] > 250.0 && (all as f32) / a_day[1] < 400.0);
        assert!(a_day[0] > 15.0 && a_day[2] < a_day[1] * 2.6);
    }
    #[test]
    fn saves_survive_a_round_trip_and_old_files_still_load() {
        let mut s = Save::default();
        s.new_day("x", 9, true);
        s.did(Stat::Dig, 5);
        assert_eq!(serde_json::from_slice::<Save>(&serde_json::to_vec(&s).unwrap()).unwrap(), s);
        let old: Save = serde_json::from_str(r#"{"coins": 7, "settings": {"size": 200}}"#).unwrap();
        assert_eq!((old.coins, old.settings.size, old.settings.photos), (7, 200.0, true));
    }
}
