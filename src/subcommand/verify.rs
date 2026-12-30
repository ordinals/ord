use super::*;

#[derive(Debug, Parser)]
#[clap(
group(
  ArgGroup::new("input")
    .required(true)
    .args(&["text", "file"])),
group(
  ArgGroup::new("signature")
    .required(true)
    .args(&["transaction", "witness"]))
)]
pub(crate) struct Verify {
  #[arg(long, help = "Verify signature made by <ADDRESS>.")]
  address: Address<NetworkUnchecked>,
  #[arg(long, help = "Verify signature over <TEXT>.")]
  text: Option<String>,
  #[arg(long, help = "Verify signature over contents of <FILE>.")]
  file: Option<PathBuf>,
  #[arg(long, help = "Verify base64-encoded <WITNESS>.")]
  witness: Option<String>,
  #[arg(long, help = "Verify base64-encoded <TRANSACTION>.")]
  transaction: Option<String>,
}

impl Verify {
  pub(crate) fn run(self) -> SubcommandResult {
    let message = if let Some(text) = &self.text {
      text.as_bytes()
    } else if let Some(file) = &self.file {
      &fs::read(file)?
    } else {
      unreachable!()
    };

    let address = self.address.assume_checked();

    if let Some(witness) = self.witness {
      bip322::Verifier::new()
        .allow_full(false)
        .allow_proof_of_funds(false)
        .allow_legacy(false)
        .allow_p2sh_simple(true)
        .verify(&address, message, &witness)
        .into_result()?;
    } else if let Some(transaction) = self.transaction {
      bip322::verify_full(&address, message, &transaction).into_result()?;
    } else {
      unreachable!();
    }

    Ok(None)
  }
}
