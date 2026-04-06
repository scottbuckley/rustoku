use std::fmt;
use crate::grid::*;

fn fmt_cell_a(f: &mut fmt::Formatter, c: u16) -> fmt::Result {
  if cell_known(c) {
    write!(f, "┌─┐")
  } else {
    let ch1 = if cell_can_be(c, DIGIT1) { "1" } else { " " };
    let ch2 = if cell_can_be(c, DIGIT2) { "2" } else { " " };
    let ch3 = if cell_can_be(c, DIGIT3) { "3" } else { " " };
    write!(f, "{}{}{}", ch1, ch2, ch3)
  }
}

fn fmt_cell_b(f: &mut fmt::Formatter, c: u16) -> fmt::Result {
  if cell_known(c) {
    write!(f, "│{}│", get_known_digit(c))
  } else {
    let ch1 = if cell_can_be(c, DIGIT4) { "4" } else { " " };
    let ch2 = if cell_can_be(c, DIGIT5) { "5" } else { " " };
    let ch3 = if cell_can_be(c, DIGIT6) { "6" } else { " " };
    write!(f, "{}{}{}", ch1, ch2, ch3)
  }
}

fn fmt_cell_c(f: &mut fmt::Formatter, c: u16) -> fmt::Result {
  if cell_known(c) {
    write!(f, "└─┘")
  } else {
    let ch1 = if cell_can_be(c, DIGIT7) { "7" } else { " " };
    let ch2 = if cell_can_be(c, DIGIT8) { "8" } else { " " };
    let ch3 = if cell_can_be(c, DIGIT9) { "9" } else { " " };
    write!(f, "{}{}{}", ch1, ch2, ch3)
  }
}

impl fmt::Display for Grid {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    for (row_idx, row) in self.rows.iter().enumerate() {

      // horizontal lines (or empty-ish lines)
      if row_idx != 0 {
        if row_idx % 3 == 0 {
          let _ = writeln!(f, "{:─>15}{:─>16}{:─>14}", "┼", "┼", "");
        } else {
          let _ = writeln!(f, "{: >15}{: >16}{: >14}", "│", "│", "");
        }
      }

      let mut row_fmt = |fmt_fn: fn(&mut fmt::Formatter, u16) -> fmt::Result| {
        for (col_idx, cell) in row.iter().enumerate() {
          let prefix = if col_idx == 0 {""} else if col_idx%3==0 {" │ "} else {"  "};
          let _ = write!(f, "{}", prefix);
          let _ = fmt_fn(f, *cell);
        }
        writeln!(f, "")
      };
      let _ = row_fmt(fmt_cell_a);
      let _ = row_fmt(fmt_cell_b);
      let _ = row_fmt(fmt_cell_c);
    }
    writeln!(f, "")
  }
}