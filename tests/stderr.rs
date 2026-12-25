use super::*;

#[test]
fn eprintln_ignores_write_errors() {
  let (reader, writer) = io::pipe().unwrap();

  drop(reader);

  let status = CommandBuilder::new("--config nonexistent settings")
    .command()
    .stderr(writer)
    .status()
    .unwrap();

  assert_eq!(status.code(), Some(1));
}
