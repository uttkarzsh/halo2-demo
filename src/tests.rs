// use halo2_proofs::{
//     dev::MockProver,
//     circuit::Value
// };
// use pasta_curves::Fp;

// use crate::circuit::TestCircuit;

// #[test]
// fn test_equal_values() {
//     let circuit = TestCircuit {
//         a: Value::known(Fp::from(5)),
//         b: Value::known(Fp::from(5)),
//     };

//     let k = 4;
//     let prover = MockProver::run(k, &circuit, vec![]).unwrap();

//     // Should pass
//     prover.assert_satisfied();
// }

// #[test]
// #[should_panic]
// fn test_unequal_values() {
//     let circuit = TestCircuit {
//         a: Value::known(Fp::from(5)),
//         b: Value::known(Fp::from(7)),
//     };

//     let k = 4;
//     let prover = MockProver::run(k, &circuit, vec![]).unwrap();

//     // Should fail
//     prover.assert_satisfied();
// }