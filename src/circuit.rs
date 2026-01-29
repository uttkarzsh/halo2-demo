use halo2_proofs::{
    circuit::{Layouter, SimpleFloorPlanner, Value},
    plonk::{Circuit, Column, Advice, ConstraintSystem, Error, Selector},
    poly::Rotation,
    pasta::Fp,
};
pub struct TestCircuit{
    pub a: [Value<Fp>; 4],
    pub b: [Value<Fp>; 4],
    pub c: [Value<Fp>; 4]
}

#[derive(Clone, Debug)]
pub struct TestConfig{
    pub a: Column<Advice>,
    pub b: Column<Advice>,
    pub c: Column<Advice>,
    pub q_add: Selector,
    pub q_mul: Selector,
    pub q_zero: Selector
}

impl Circuit<Fp> for TestCircuit {
    type Config = TestConfig;
    type FloorPlanner = SimpleFloorPlanner;

    fn without_witnesses(&self) -> Self {
        Self {
            a: [Value::unknown(); 4],
            b: [Value::unknown(); 4],
            c: [Value::unknown(); 4]
        }
    }

    fn configure(meta: &mut ConstraintSystem<Fp>) -> Self::Config {
        let q_add = meta.selector();
        let q_mul = meta.selector();
        let q_zero = meta.selector();
        let a = meta.advice_column();
        let b = meta.advice_column();
        let c = meta.advice_column();

        meta.create_gate("addition gate", |meta|{
            let a = meta.query_advice(a, Rotation::cur());
            let b = meta.query_advice(b, Rotation::cur());
            let c = meta.query_advice(c, Rotation::cur());
            let q_add = meta.query_selector(q_add);

            vec![q_add * (a + b - c)]
        });

        meta.create_gate("multiplication gate", |meta|{
            let a = meta.query_advice(a, Rotation::cur());
            let b = meta.query_advice(b, Rotation::cur());
            let c = meta.query_advice(c, Rotation::cur());
            let q_mul = meta.query_selector(q_mul);

            vec![q_mul * (a * b - c)]
        });

        meta.create_gate("c is zero", |meta| {
            let c = meta.query_advice(c, Rotation::cur());
            let q_zero = meta.query_selector(q_zero);

            vec![q_zero * c]
        });

        meta.enable_equality(a);
        meta.enable_equality(b);
        meta.enable_equality(c);

        TestConfig { a, b, c, q_add, q_mul, q_zero }
    }

    fn synthesize(&self, config: Self::Config, mut layouter: impl Layouter<Fp>) -> Result<(), Error>{
        layouter.assign_region(|| "roots of equation", 
        |mut region| {
            config.q_mul.enable(&mut region, 0)?;
            config.q_mul.enable(&mut region, 1)?;
            config.q_add.enable(&mut region, 2)?;
            config.q_add.enable(&mut region, 3)?;
            config.q_zero.enable(&mut region, 3)?;


            let a0 = region.assign_advice(
                || "a0",
                config.a,
                0,
                || self.a[0],
            )?;
            
            let a1 = region.assign_advice(
                || "a1",
                config.a,
                1,
                || self.a[1],
            )?;

            let a2 = region.assign_advice(
                || "a2",
                config.a,
                2,
                || self.a[2],
            )?;

            let a3 = region.assign_advice(
                || "a3",
                config.a,
                3,
                || self.a[3],
            )?;

            let b0 = region.assign_advice(
                || "b0",
                config.b,
                0,
                || self.b[0],
            )?;
            
            let b1 = region.assign_advice(
                || "b1",
                config.b,
                1,
                || self.b[1],
            )?;

            let b2 = region.assign_advice(
                || "b2",
                config.b,
                2,
                || self.b[2],
            )?;

            let b3 = region.assign_advice(
                || "b3",
                config.b,
                3,
                || self.b[3],
            )?;

            let c0 = region.assign_advice(
                || "c0",
                config.c,
                0,
                || self.c[0],
            )?;
            
            let c1 = region.assign_advice(
                || "c1",
                config.c,
                1,
                || self.c[1],
            )?;

            let c2 = region.assign_advice(
                || "c2",
                config.c,
                2,
                || self.c[2],
            )?;

            let c3 = region.assign_advice(
                || "c3",
                config.c,
                3,
                || self.c[3],
            )?;

            region.constrain_equal(a0.cell(), b0.cell())?;
            region.constrain_equal(b0.cell(), b1.cell())?;
            region.constrain_equal(c0.cell(), a2.cell())?;
            region.constrain_equal(c1.cell(), b2.cell())?;
            region.constrain_equal(c1.cell(), b2.cell())?;
            region.constrain_equal(c2.cell(), a3.cell())?;

            Ok(())
        })
    }
}