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

use super::*;
use crate::ComputeKey;

impl<N: Network> PrivateKey<N> {
    /// Returns an account private key from scalar components.
    ///
    /// MPC/DKG-recovered keys do not have an account seed. The seed is set to zero
    /// and must not be used for serialization or seed-based derivation.
    #[inline]
    pub fn from_signature_keys(sk_sig: Scalar<N>, r_sig: Scalar<N>) -> Result<Self> {
        let private_key = Self { seed: Field::zero(), sk_sig, r_sig };
        let _ = ComputeKey::try_from(&private_key)?;
        Ok(private_key)
    }
}
