use annsim25_xdevs_mqtt::Efp;
use xdevs::simulation::RootCoordinator;

fn main() {
    let start = std::time::Instant::now();

    let req_period = 5.0;
    let proc_time = 3.0;
    let model = Efp::new("efp", req_period, proc_time);

    let t_stop = 60.0;
    let mut sim = RootCoordinator::new(model);
    sim.simulate(t_stop);

    println!("Elapsed time: {:?}", start.elapsed());
}
