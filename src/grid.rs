pub use crate::globals::*;

pub struct Grid {
  pub rows: [[CellState ; 9] ; 9]
}

impl Grid {
  pub fn new() -> Self {
    Self { rows: [[DIGIT_MASK ; 9] ; 9] }
  }
}

#[inline]
pub fn cell_known(cs: CellState) -> bool { cs & DIGIT_MASK == 0 }

#[inline]
pub fn get_known_digit(cs: CellState) -> Digit { (cs >> 9) as Digit }

#[inline]
pub fn cell_can_be(dm: DigitMask, cs: CellState) -> bool { cs & dm != 0 }

#[inline]
pub fn digit_to_digitmask(d: Digit) -> DigitMask { 0b1 << d }

// not used for anything that needs to be fast, but useful as an
// intermediary representation for parsing etc.
pub enum ComputedCell {
  Solved(Digit),
  Cands(Vec<Digit>)
}

impl ComputedCell {
  pub fn encode_cell_state(&self) -> CellState {
    match self {
      ComputedCell::Solved(d) => (*d as CellState) << 9,
      ComputedCell::Cands(cands) => {
        let mut i: CellState = 0;
        for d in cands {
        //   println!("{}", c);
          i |= 1 << (d-1);
        }
        i
      }
    }
  }
}


// regular (enumerated) iterator
impl<'a> IntoIterator for &'a Grid {
  type Item = (RowCol, RowCol, CellState);
  type IntoIter = GridIterator<'a>;

  fn into_iter(self) -> Self::IntoIter {
    GridIterator {
      grid: self,
      r: 0, c: 0,
    }
  }
}

pub struct GridIterator<'a> {
  grid: &'a Grid,
  r: RowCol,
  c: RowCol,
}

impl<'a> Iterator for GridIterator<'a> {
  type Item = (RowCol, RowCol, CellState);
  fn next(&mut self) -> Option<(RowCol, RowCol, CellState)> {
    if self.r > 8 { return None; }
    let result = (self.r, self.c, self.grid.rows[self.r as usize][self.c as usize]);
    self.c += 1;
    if self.c > 8 {
      self.c = 0;
      self.r += 1;
    }
    Some(result)
  }
}

// iterator for visible cells

impl Grid {
  pub fn iter_visible(&self, r: RowCol, c: RowCol) -> VisibleIterator {
    VisibleIterator::new(r, c, self)
  }
}

pub struct VisibleIterator<'a> {
  grid: &'a Grid,
  r: RowCol, c: RowCol,
  r0: RowCol, c0: RowCol,
  mode: u8, // 0 = row, 1 = col, 2 = region
  index: u8,
}

impl<'a> VisibleIterator<'a> {
  pub fn new(r: RowCol, c: RowCol, g: &'a Grid) -> Self {
    Self {
      grid: g,
      r: r, c: c,
      r0: r - r % 3,
      c0: c - c % 3,
      mode: 0,
      index: 0,
    }
  }
}

impl<'a> Iterator for VisibleIterator<'a> {
  type Item = (RowCol, RowCol, CellState);
  fn next(&mut self) -> Option<(RowCol, RowCol, CellState)> {
    if self.index > 8 {
      self.index = 0;
      self.mode += 1;
    }
    match self.mode {
      0 => {
        if self.index == self.c {
          self.index += 1;
          return self.next();
        }
        let r_ = self.r;
        let c_ = self.index;
        return Some((r_, c_, self.grid.rows[r_ as usize][c_ as usize]));
      },
      1 => {
        if self.index == self.r {
          self.index += 1;
          return self.next();
        }
        let r_ = self.index;
        let c_ = self.c;
        return Some((r_, c_, self.grid.rows[r_ as usize][c_ as usize]));
      },
      2 => {
        let r_ = self.r0 + self.index / 3;
        let c_ = self.c0 + self.index % 3;
        if r_ == self.r || c_ == self.c {
          self.index += 1;
          return self.next();
        }
        return Some((r_, c_, self.grid.rows[r_ as usize][c_ as usize]));
      },
      _ => return None
    }
  }
}