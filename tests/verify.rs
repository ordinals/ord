use super::*;

#[test]
fn verify() {
  assert_eq!(
    CommandBuilder::new([
      "verify",
      "--address", "bc1q9vza2e8x573nczrlzms0wvx3gsqjx7vavgkx0l",
      "--text", "Hello World",
      "--witness", "AkcwRAIgZRfIY3p7/DoVTty6YZbWS71bc5Vct9p9Fia83eRmw2QCICK/ENGfwLtptFluMGs2KsqoNSk89pO7F29zJLUx9a/sASECx/EgAxlkQpQ9hYjgGu6EBCPMVPwVIVJqO4XCsMvViHI="
    ])
    .run_and_extract_stdout(),
    ""
  );
}

#[test]
fn verify_fails() {
  CommandBuilder::new([
      "verify",
      "--address", "bc1q9vza2e8x573nczrlzms0wvx3gsqjx7vavgkx0l",
      "--text", "Hello World - this should fail",
      "--witness", "AkcwRAIgZRfIY3p7/DoVTty6YZbWS71bc5Vct9p9Fia83eRmw2QCICK/ENGfwLtptFluMGs2KsqoNSk89pO7F29zJLUx9a/sASECx/EgAxlkQpQ9hYjgGu6EBCPMVPwVIVJqO4XCsMvViHI="
  ])
  .expected_exit_code(1)
  .stderr_regex("error: Invalid signature.*")
  .run_and_extract_stdout();
}

#[test]
fn witness_and_transaction_conflict() {
  CommandBuilder::new([
      "verify",
      "--address", "bc1q9vza2e8x573nczrlzms0wvx3gsqjx7vavgkx0l",
      "--text", "Hello World",
      "--transaction", "asdf",
      "--witness", "AkcwRAIgZRfIY3p7/DoVTty6YZbWS71bc5Vct9p9Fia83eRmw2QCICK/ENGfwLtptFluMGs2KsqoNSk89pO7F29zJLUx9a/sASECx/EgAxlkQpQ9hYjgGu6EBCPMVPwVIVJqO4XCsMvViHI="
  ])
  .expected_exit_code(2)
  .stderr_regex(".*error.*")
  .run_and_extract_stdout();
}

#[test]
fn verify_with_transaction() {
  let address = Address::from_str("bc1q9vza2e8x573nczrlzms0wvx3gsqjx7vavgkx0l")
    .unwrap()
    .assume_checked();

  let private_key =
    bitcoin::PrivateKey::from_wif("L3VFeEujGtevx9w18HD1fhRbCH67Az2dpCymeRE1SoPK6XQtaN2k").unwrap();

  let proof = bip322::sign_full(&address, "Hello World", &[private_key], None).unwrap();

  for tx in [proof.to_string(), proof.to_unprefixed_base64()] {
    assert_eq!(
      CommandBuilder::new([
        "verify",
        "--address",
        "bc1q9vza2e8x573nczrlzms0wvx3gsqjx7vavgkx0l",
        "--text",
        "Hello World",
        "--transaction",
        &tx,
      ])
      .run_and_extract_stdout(),
      ""
    );
  }
}

#[test]
fn verify_p2sh_p2wpkh_witness() {
  assert_eq!(
    CommandBuilder::new([
      "verify",
      "--address",
      "3HSVzEhCFuH9Z3wvoWTexy7BMVVp3PjS6f",
      "--text",
      "Hello World",
      "--witness",
      "AkgwRQIhAMd2wZSY3x0V9Kr/NClochoTXcgDaGl3OObOR17yx3QQAiBVWxqNSS+CKen7bmJTG6YfJjsggQ4Fa2RHKgBKrdQQ+gEhAxa5UDdQCHSQHfKQv14ybcYm1C9y6b12xAuukWzSnS+w",
    ])
    .run_and_extract_stdout(),
    ""
  );

  CommandBuilder::new([
    "verify",
    "--address",
    "3HSVzEhCFuH9Z3wvoWTexy7BMVVp3PjS6f",
    "--text",
    "Hello World - this should fail",
    "--witness",
    "AkgwRQIhAMd2wZSY3x0V9Kr/NClochoTXcgDaGl3OObOR17yx3QQAiBVWxqNSS+CKen7bmJTG6YfJjsggQ4Fa2RHKgBKrdQQ+gEhAxa5UDdQCHSQHfKQv14ybcYm1C9y6b12xAuukWzSnS+w",
  ])
  .expected_exit_code(1)
  .stderr_regex("error: Invalid signature.*")
  .run_and_extract_stdout();
}
