use annsim25_xdevs_mqtt::Efp;
use xdevs::simulation::rt::{RootCoordinator, RootCoordinatorConfig};

#[tokio::main]
async fn main() {
    let start = std::time::Instant::now();

    let req_period = 5.0;
    let proc_time = 3.0;
    let model = Efp::new("efp", req_period, proc_time);

    let t_stop = 60.0;
    let config = RootCoordinatorConfig::default();
    let sim = RootCoordinator::new(model, config);
    sim.simulate(t_stop).await;

    println!("Elapsed time: {:?}", start.elapsed());
}
