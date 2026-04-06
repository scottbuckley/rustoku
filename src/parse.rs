use regex::Regex;
use itertools::Itertools;
use crate::grid::*;

impl Grid {
  pub fn parse_into_ccs(s: &str) -> Option<[ComputedCell; 81]> {
    let re_grid = Regex::new(r"^([0-9]|\[[1-9]{0,8}\]){81}$").unwrap();
    let re_cell = Regex::new(r"[0-9]|\[[1-9]{0,8}\]").unwrap();
    let re_digit = Regex::new(r"[1-9]").unwrap();
    //let ccs : [ComputedCell; 81];
    if re_grid.is_match(s) {
      re_cell.find_iter(s).map(|ds_m| {
        let ds = ds_m.as_str();
        match ds.parse() {
          Ok(d) => if d==0 { ComputedCell::Cands((1..=9).collect()) } else { ComputedCell::Solved(d) },
          Err(_) => ComputedCell::Cands(
            re_digit.find_iter(ds_m.as_str()).map(|cs_m| {
              cs_m.as_str().parse().unwrap()
            }).collect()
          )
        }
      }).collect_array()
    } else {
      None
    }
  }

  pub fn parse(s: &str) -> Option<Self> {
    Grid::parse_into_ccs(s).map(|ccs| {
      Self { rows: std::array::from_fn(|r| std::array::from_fn(|c| { ccs[r*9+c].encode_cell_state() }))}
    })
  }
}