use super::*;

#[test]
fn version_flag_prints_version() {
  CommandBuilder::new("--version")
    .stdout_regex("ord .*\n")
    .run_and_extract_stdout();
}

#[test]
fn minimum_supported_rust_version_is_consistent() {
  #[track_caller]
  fn case(path: &str, expected: &str) {
    assert!(
      fs::read_to_string(path).unwrap().contains(expected),
      "`{path}` does not contain `{expected}`",
    );
  }

  let version = env!("CARGO_PKG_RUST_VERSION");

  case(
    ".github/workflows/ci.yaml",
    &format!("toolchain: {version}"),
  );

  case("Dockerfile", &format!("FROM rust:{version}-bookworm"));

  case("README.md", &format!("`rustc` version {version} or later"));
}
