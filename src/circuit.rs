use halo2_proofs::{
    circuit::{Layouter, SimpleFloorPlanner, Value},
    plonk::{
        Advice, Circuit, Column, ConstraintSystem, Error, Selector,
    },
    poly::Rotation,
    pasta::Fp,
};

#[derive(Clone, Debug)]
pub struct EqGateConfig {
    pub x: Column<Advice>,
    pub y: Column<Advice>,
    pub s: Selector,
}

#[derive(Clone, Debug)]
pub struct EqGateCircuit {
    pub x: Value<Fp>,
    pub y: Value<Fp>,
}

impl Circuit<Fp> for EqGateCircuit {
    type Config = EqGateConfig;
    type FloorPlanner = SimpleFloorPlanner;

    fn without_witnesses(&self) -> Self {
        Self {
            x: Value::unknown(),
            y: Value::unknown(),
        }
    }

    fn configure(meta: &mut ConstraintSystem<Fp>) -> EqGateConfig {
        let x = meta.advice_column();
        let y = meta.advice_column();
        let s = meta.selector();

        meta.create_gate("x equals y", |meta| {
            let s = meta.query_selector(s);
            let x = meta.query_advice(x, Rotation::cur());
            let y = meta.query_advice(y, Rotation::cur());

            vec![s * (x - y)]
        });

        EqGateConfig { x, y, s }
    }

    fn synthesize(
        &self,
        config: EqGateConfig,
        mut layouter: impl Layouter<Fp>,
    ) -> Result<(), Error> {
        layouter.assign_region(
            || "assign x == y",
            |mut region| {
                config.s.enable(&mut region, 0)?;

                region.assign_advice(
                    || "x",
                    config.x,
                    0,
                    || self.x,
                )?;

                region.assign_advice(
                    || "y",
                    config.y,
                    0,
                    || self.y,
                )?;

                Ok(())
            },
        )
    }
}