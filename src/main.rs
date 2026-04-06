mod globals;
mod grid;
mod formatting;
mod parse;
mod solve;

use grid::*;
use solve::*;

fn main() {
  let og = Grid::parse("20001000000000000000000040000[2345]000000000000000050000000000000000000000000000000007").unwrap();
  let solver = Solver::new(og);
  solver.print_grid();
  // let step = find_step(og);
  // println!("{}", og);
  // println!("{}", step);
}
