use {super::*, bitcoin::script};

#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
pub(crate) struct InputWeight {
  pub(crate) txid: Txid,
  pub(crate) vout: u32,
  pub(crate) weight: u32,
}

impl InputWeight {
  const ECDSA_SIGNATURE_SIZE: usize = 73;
  const PUBLIC_KEY_SIZE: usize = 33;

  fn new(outpoint: OutPoint, script_sig: ScriptBuf, witness: Witness) -> Self {
    Self {
      txid: outpoint.txid,
      vout: outpoint.vout,
      weight: TxIn {
        previous_output: outpoint,
        script_sig,
        sequence: Sequence::ENABLE_RBF_NO_LOCKTIME,
        witness,
      }
      .segwit_weight()
      .to_wu()
      .try_into()
      .unwrap(),
    }
  }

  pub(crate) fn p2pkh(outpoint: OutPoint) -> Self {
    Self::new(
      outpoint,
      script::Builder::new()
        .push_slice([0; Self::ECDSA_SIGNATURE_SIZE])
        .push_slice([0; Self::PUBLIC_KEY_SIZE])
        .into_script(),
      Witness::new(),
    )
  }

  pub(crate) fn p2wpkh(outpoint: OutPoint) -> Self {
    Self::new(
      outpoint,
      ScriptBuf::new(),
      Witness::from_slice(&[
        [0; Self::ECDSA_SIGNATURE_SIZE].as_slice(),
        [0; Self::PUBLIC_KEY_SIZE].as_slice(),
      ]),
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn input_weights() {
    assert_eq!(InputWeight::p2pkh(OutPoint::null()).weight, 597);
    assert_eq!(InputWeight::p2wpkh(OutPoint::null()).weight, 273);
  }
}
