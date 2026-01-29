use halo2_proofs::{
    dev::MockProver,
    circuit::Value,
    pasta:: Fp
};
use std::ops::Neg;
use halo2_demo::circuit::*;

fn fp(x: u64) -> Value<Fp>{
    Value::known(Fp::from(x))
}

fn main(){
    let circuit = TestCircuit{
        a: [
            fp(1).neg(),
            fp(4),
            fp(1),
            fp(3).neg(),
        ],
        b: [
            fp(1).neg(),
            fp(1).neg(),
            fp(4).neg(),
            fp(3),
        ],
        c: [
            fp(1),
            fp(4).neg(),
            fp(3).neg(),
            fp(0),
        ],
    };

    let k = 8;
    let prover = MockProver::run(k, &circuit,vec![]).unwrap();

    prover.assert_satisfied();
}