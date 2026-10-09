use cyb_chain::oracle::OracleValue;
fn main() {
    let v = OracleValue {
        feed: "SOL/USD".into(),
        value: 150.0,
        confidence: Some(0.9),
        timestamp_ms: 1,
        source: "demo-fixture".into(),
    };
    v.validate().unwrap();
    println!("{:?}", v);
}
