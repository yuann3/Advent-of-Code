//! Helpers for Advent of Code solutions. Start each day with `use aoc_lib::prelude::*;`.

pub use anyhow;

pub mod grid;
pub mod lisp;
pub mod math;
pub mod parse;
pub mod pathfinding;
pub mod runner;

/// Everything a day usually needs, in one import.
pub mod prelude {
    pub use crate::grid::{Dir, Grid, Point};
    pub use crate::math::*;
    pub use crate::parse::ParseExt;
    pub use crate::pathfinding::*;
    pub use anyhow::{Context, Result, anyhow, bail, ensure};
    pub use itertools::Itertools;
    pub use rustc_hash::{FxHashMap, FxHashSet};
    pub use std::cmp::{Ordering, Reverse};
    pub use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
    pub use std::fmt::Display;
}
