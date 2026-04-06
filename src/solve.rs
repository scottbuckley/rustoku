mod known_collision;
use std::collections::VecDeque;

use crate::globals::{self, *};
use crate::grid::Grid;

pub enum Group {
  Row{idx: RowCol}, Col{idx: RowCol}, Box{idx: RowCol}
}

pub struct Coords {
  r: RowCol, c: RowCol,
}

pub enum Delta {
  MustBe{p: Coords, d: RowCol},
  CantBe{p: Coords, cs: CellState}
}

pub enum StratDelta {
  KnownCollision{d: Digit, p: Vec<Coords>, kp: Coords},
  HiddenSingle{p: Coords, d: Digit}
}

pub trait Strategy {
  // fn new(g: &Grid) -> Self;
  fn clear_cache(&mut self) -> ();
  fn try_solve(&mut self, g: &Grid) -> Vec<StratDelta>;
}

pub struct Solver {
  grid: Grid,
  next_strat_idx: usize,
  cur_strats: Vec<Box<dyn Strategy>>,
  next_deltas: VecDeque<StratDelta>,
}

impl Solver {
  pub fn new(g: Grid) -> Self {
    Self {
      grid: g,
      next_strat_idx: 0,
      cur_strats: Vec::new(),
      next_deltas: VecDeque::new(),
    }
  }
  pub fn print_grid(&self) -> () { print!("{}", self.grid); }

  fn strat_factory(level: usize, g: &Grid) -> Option<Box<dyn Strategy>> {
    match level {
      0 => Some(Box::new(known_collision::KnownCollision::new(g))),
      _ => None
    }
  }

  pub fn next_delta(&mut self) -> Option<StratDelta> {
    match self.next_deltas.pop_front() {
      Some(sd) => Some(sd),
      None => {
        for delta in self.find_more_deltas() {
          self.next_deltas.push_back(delta);
        }

      }
    }
  }

  pub fn find_more_deltas(&mut self) -> Vec<StratDelta> {

  }


}