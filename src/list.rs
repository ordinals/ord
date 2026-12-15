use super::*;

pub(crate) struct List<I>(pub(crate) I);

impl<I> Display for List<I>
where
  I: IntoIterator + Copy,
  I::Item: Display,
{
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (i, item) in self.0.into_iter().enumerate() {
      if i > 0 {
        write!(f, ", ")?;
      }

      write!(f, "{item}")?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    assert_eq!(List([0; 0]).to_string(), "");
    assert_eq!(List([1]).to_string(), "1");
    assert_eq!(List([1, 2, 3]).to_string(), "1, 2, 3");
  }
}
