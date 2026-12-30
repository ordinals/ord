use super::*;

#[test]
fn verify() {
  for witness in [
    "AkcwRAIgZRfIY3p7/DoVTty6YZbWS71bc5Vct9p9Fia83eRmw2QCICK/ENGfwLtptFluMGs2KsqoNSk89pO7F29zJLUx9a/sASECx/EgAxlkQpQ9hYjgGu6EBCPMVPwVIVJqO4XCsMvViHI=",
    "smpAkcwRAIgZRfIY3p7/DoVTty6YZbWS71bc5Vct9p9Fia83eRmw2QCICK/ENGfwLtptFluMGs2KsqoNSk89pO7F29zJLUx9a/sASECx/EgAxlkQpQ9hYjgGu6EBCPMVPwVIVJqO4XCsMvViHI=",
  ] {
    assert_eq!(
      CommandBuilder::new([
        "verify",
        "--address",
        "bc1q9vza2e8x573nczrlzms0wvx3gsqjx7vavgkx0l",
        "--text",
        "Hello World",
        "--witness",
        witness,
      ])
      .run_and_extract_stdout(),
      ""
    );
  }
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
        &address.to_string(),
        "--text",
        "Hello World",
        "--transaction",
        &tx,
      ])
      .run_and_extract_stdout(),
      ""
    );

    CommandBuilder::new([
      "verify",
      "--address",
      &address.to_string(),
      "--text",
      "Hello World - this should fail",
      "--transaction",
      &tx,
    ])
    .expected_exit_code(1)
    .stderr_regex("error: To sign transaction invalid.*")
    .run_and_extract_stdout();
  }
}

#[test]
fn verify_rejects_mismatched_variant() {
  let address = Address::from_str("bc1q9vza2e8x573nczrlzms0wvx3gsqjx7vavgkx0l")
    .unwrap()
    .assume_checked();

  let private_key =
    bitcoin::PrivateKey::from_wif("L3VFeEujGtevx9w18HD1fhRbCH67Az2dpCymeRE1SoPK6XQtaN2k").unwrap();

  let full = bip322::sign_full(&address, "Hello World", &[private_key], None).unwrap();

  for tx in [full.to_string(), full.to_unprefixed_base64()] {
    CommandBuilder::new([
      "verify",
      "--address",
      &address.to_string(),
      "--text",
      "Hello World",
      "--witness",
      &tx,
    ])
    .expected_exit_code(1)
    .stderr_regex("error: Signature variant `full` is not allowed by verifier policy.*")
    .run_and_extract_stdout();
  }

  CommandBuilder::new([
    "verify",
    "--address",
    &address.to_string(),
    "--text",
    "Hello World",
    "--transaction",
    "smpAkcwRAIgZRfIY3p7/DoVTty6YZbWS71bc5Vct9p9Fia83eRmw2QCICK/ENGfwLtptFluMGs2KsqoNSk89pO7F29zJLUx9a/sASECx/EgAxlkQpQ9hYjgGu6EBCPMVPwVIVJqO4XCsMvViHI=",
  ])
  .expected_exit_code(1)
  .stderr_regex("error: Signature is a `simple` variant, expected `full`.*")
  .run_and_extract_stdout();
}

#[test]
fn verify_rejects_inconclusive() {
  let program = bitcoin::WitnessProgram::new(bitcoin::WitnessVersion::V2, &[0u8; 32]).unwrap();
  let address = Address::from_witness_program(program, Network::Bitcoin);
  let to_spend = bip322::create_to_spend(&address, "Hello World");
  let to_sign = bip322::create_to_sign_tx(
    &to_spend,
    ScriptBuf::new(),
    Witness::new(),
    bip322::LockParams::default(),
  )
  .unwrap();

  CommandBuilder::new([
    "verify",
    "--address",
    &address.to_string(),
    "--text",
    "Hello World",
    "--transaction",
    &bip322::Proof::Full(to_sign).to_string(),
  ])
  .expected_exit_code(1)
  .stderr_regex("error: Signature verification inconclusive.*")
  .run_and_extract_stdout();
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
