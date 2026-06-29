// Copyright (c) 2019-2026 Provable Inc.
// This file is part of the snarkVM library.

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at:

// http://www.apache.org/licenses/LICENSE-2.0

// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

#[cfg(test)]
use snarkvm::{
    ledger::{
        query::Query,
        store::{
            ConsensusStore,
            helpers::memory::{BlockMemory, ConsensusMemory},
        },
    },
    prelude::*,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    // INPUTS, CHANGE TO YOUR OWN VALUES
    const RECOVERED_SK_SIG: &str = "";
    const RECOVERED_R_SIG: &str = "";
    const EXPECTED_SENDER: &str = "";
    const RECIPIENT: &str = "";
    const AMOUNT_MICROCREDITS: u64 = 0;
    const PRIORITY_FEE_MICROCREDITS: u64 = 0;
    const ALEO_ENDPOINT: &str = "https://api.explorer.provable.com/v1";
    const NETWORK_PATH: &str = "mainnet";
    const PROGRAM_ID: &str = "credits.aleo";
    const FUNCTION_NAME: &str = "transfer_public";

    type CurrentNetwork = MainnetV0;
    type CurrentMemory = ConsensusMemory<CurrentNetwork>;

    #[test]
    fn recovered_transfer() -> Result<()> {
        let sk_sig = scalar_from_recovered_hex("RECOVERED_SK_SIG", RECOVERED_SK_SIG)?;
        let r_sig = scalar_from_recovered_hex("RECOVERED_R_SIG", RECOVERED_R_SIG)?;
        let private_key = PrivateKey::<CurrentNetwork>::from_signature_keys(sk_sig, r_sig)?;

        let sender = Address::try_from(&private_key)?;
        let expected_sender = Address::<CurrentNetwork>::from_str(EXPECTED_SENDER)?;
        ensure!(sender == expected_sender, "derived sender {sender} does not match EXPECTED_SENDER {expected_sender}");

        let recipient = Address::<CurrentNetwork>::from_str(RECIPIENT)?;

        println!("sender: {sender}");
        println!("recipient: {recipient}");
        println!("amount: {AMOUNT_MICROCREDITS} microcredits");
        println!("priority fee: {PRIORITY_FEE_MICROCREDITS} microcredits");

        let query = Query::<CurrentNetwork, BlockMemory<CurrentNetwork>>::try_from(ALEO_ENDPOINT)?;
        let store = ConsensusStore::<CurrentNetwork, CurrentMemory>::open(0u16)?;
        let vm = VM::from(store)?;

        let inputs = [
            Value::<CurrentNetwork>::from_str(&recipient.to_string())?,
            Value::<CurrentNetwork>::from_str(&format!("{AMOUNT_MICROCREDITS}u64"))?,
        ];
        let transaction = vm.execute(
            &private_key,
            (PROGRAM_ID, FUNCTION_NAME),
            inputs.iter(),
            None,
            PRIORITY_FEE_MICROCREDITS,
            Some(&query),
            &mut rand::rng(),
        )?;

        println!("transaction id: {}", transaction.id());
        let response: serde_json::Value = ureq::post(&format!("{ALEO_ENDPOINT}/{NETWORK_PATH}/transaction/broadcast"))
            .send_json(&transaction)?
            .body_mut()
            .read_json()?;
        println!("{}", serde_json::to_string_pretty(&response)?);

        Ok(())
    }

    fn scalar_from_recovered_hex(name: &str, input: &str) -> Result<Scalar<CurrentNetwork>> {
        let mut bytes = hex_to_bytes(input)?;
        ensure!(bytes.len() == Scalar::<CurrentNetwork>::size_in_bytes(), "{name} must be 32 bytes");

        bytes.reverse();
        Ok(Scalar::read_le(bytes.as_slice())?)
    }

    fn hex_to_bytes(input: &str) -> Result<Vec<u8>> {
        let input = input.strip_prefix("0x").unwrap_or(input);
        ensure!(input.len() % 2 == 0, "hex string must have even length");

        (0..input.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&input[i..i + 2], 16).map_err(|err| anyhow!("invalid hex at byte {i}: {err}")))
            .collect()
    }
}
