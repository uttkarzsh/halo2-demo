use halo2_proofs::dev::MockProver;
use pasta_curves::Fp;

use crate::circuit::EqGateCircuit;

#[test]
fn test_equal_values() {
    let circuit = EqGateCircuit {
        x: halo2_proofs::circuit::Value::known(Fp::from(5)),
        y: halo2_proofs::circuit::Value::known(Fp::from(5)),
    };

    let k = 4;
    let prover = MockProver::run(k, &circuit, vec![]).unwrap();

    // Should pass
    prover.assert_satisfied();
}

#[test]
#[should_panic]
fn test_unequal_values() {
    let circuit = EqGateCircuit {
        x: halo2_proofs::circuit::Value::known(Fp::from(5)),
        y: halo2_proofs::circuit::Value::known(Fp::from(7)),
    };

    let k = 4;
    let prover = MockProver::run(k, &circuit, vec![]).unwrap();

    // Should fail
    prover.assert_satisfied();
}