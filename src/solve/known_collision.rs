use crate::solve::*;
use crate::grid::*;

pub struct KnownCollision {
  cache: [[bool ; 9] ; 9]
}

impl KnownCollision {
  pub fn new(_: &crate::grid::Grid) -> Self {
    Self { cache: [[false ; 9] ; 9] }
  }
}

impl Strategy for KnownCollision {
  fn clear_cache(&mut self) -> () {
    self.cache = [[false ; 9] ; 9];
  }

  fn try_solve(&mut self, g: &Grid) -> Vec<StratDelta> {
    let mut deltas = Vec::new();
    for (r, c, cs) in g {
      if cell_known(cs) && !self.cache[r as usize][c as usize] {
        self.cache[r as usize][c as usize] = true;

        let d = get_known_digit(cs);
        let dm = digit_to_digitmask(d);
        let mut changed_cells: Vec<Coords> = Vec::new();
        for (r_, c_, cs) in g.iter_visible(r, c) {
          if cell_can_be(dm, cs) {
            changed_cells.push(Coords{r:r_, c:c_});
          }
        }
        
        if changed_cells.len() > 0 {
          deltas.push(StratDelta::KnownCollision{d: d, p: changed_cells, kp: Coords{r:r, c:c}});
        }
      }
    }
    return deltas;
  }
}