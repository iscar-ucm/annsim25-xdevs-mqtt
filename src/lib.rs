use std::collections::HashMap;
use xdevs::modeling::*;

pub struct Generator {
    component: Component,
    sigma: f64,
    period: f64,
    count: usize,
    out_req: OutPort<usize>,
}
impl Generator {
    pub fn new(name: &str, period: f64) -> Self {
        let mut component = Component::new(name);
        let out_req = component.add_out_port::<usize>("out_req");
        Self {
            sigma: period,
            period,
            count: 0,
            out_req,
            component,
        }
    }
}
impl Atomic for Generator {
    fn get_component(&self) -> &Component {
        &self.component
    }
    fn get_component_mut(&mut self) -> &mut Component {
        &mut self.component
    }
    fn lambda(&self) {
        // Safety: adding message on atomic model's output port at lambda
        unsafe { self.out_req.add_value(self.count) };
    }
    fn delta_int(&mut self) {
        self.count += 1;
        self.sigma = self.period;
    }
    fn delta_ext(&mut self, e: f64) {
        self.sigma -= e;
    }
    fn ta(&self) -> f64 {
        self.sigma
    }
}

pub struct Processor {
    component: Component,
    sigma: f64,
    time: f64,
    job: Option<usize>,
    in_req: InPort<usize>,
    out_res: OutPort<usize>,
}
impl Processor {
    pub fn new(name: &str, time: f64) -> Self {
        let mut component = Component::new(name);
        let in_req = component.add_in_port::<usize>("in_req");
        let out_res = component.add_out_port::<usize>("out_res");
        Self {
            sigma: f64::INFINITY,
            time,
            job: None,
            in_req,
            out_res,
            component,
        }
    }
}
impl Atomic for Processor {
    fn get_component(&self) -> &Component {
        &self.component
    }
    fn get_component_mut(&mut self) -> &mut Component {
        &mut self.component
    }
    fn lambda(&self) {
        if let Some(job) = self.job {
            // Safety: adding message on atomic model's output port at lambda
            unsafe { self.out_res.add_value(job) };
        }
    }
    fn delta_int(&mut self) {
        self.sigma = f64::INFINITY;
        self.job = None;
    }
    fn delta_ext(&mut self, e: f64) {
        self.sigma -= e;
        if self.job.is_none() {
            // Safety: reading messages on atomic model's input port at delta_ext
            self.job = Some(*unsafe { self.in_req.get_values() }.first().unwrap());
            self.sigma = self.time;
        }
    }
    fn ta(&self) -> f64 {
        self.sigma
    }
}

pub struct Transducer {
    component: Component,
    in_req: InPort<usize>,
    in_res: InPort<usize>,
    pending_req: HashMap<usize, f64>,
}

impl Transducer {
    pub fn new(name: &str) -> Self {
        let mut component = Component::new(name);
        let in_req = component.add_in_port::<usize>("in_req");
        let in_res = component.add_in_port::<usize>("in_res");
        Self {
            in_req,
            in_res,
            component,
            pending_req: HashMap::new(),
        }
    }
}
impl Atomic for Transducer {
    fn get_component(&self) -> &Component {
        &self.component
    }
    fn get_component_mut(&mut self) -> &mut Component {
        &mut self.component
    }
    fn lambda(&self) {}
    fn delta_int(&mut self) {}
    fn delta_ext(&mut self, e: f64) {
        let t = self.component.get_t_last() + e;
        // Safety: reading messages on atomic model's input port at delta_ext
        for job in unsafe { self.in_req.get_values() }.iter() {
            self.pending_req.insert(*job, t);
        }
        // Safety: reading messages on atomic model's input port at delta_ext
        for job in unsafe { self.in_res.get_values() }.iter() {
            let t_req = self.pending_req.remove(job).unwrap();
            println!("    Processing time for job {job}: {}", t - t_req);
        }
    }
    fn ta(&self) -> f64 {
        f64::INFINITY
    }
}

pub struct ExperimentalFrame {
    coupled: Coupled,
}

impl ExperimentalFrame {
    pub fn new(name: &str, req_period: f64) -> Self {
        let mut coupled = Coupled::new(name);

        coupled.add_in_port::<usize>("in_res");
        coupled.add_out_port::<usize>("out_req");

        let generator = Generator::new("g", req_period);
        let transducer = Transducer::new("t");

        coupled.add_component(Box::new(generator));
        coupled.add_component(Box::new(transducer));

        coupled.add_eic("in_res", "t", "in_res");
        coupled.add_ic("g", "out_req", "t", "in_req");
        coupled.add_eoc("g", "out_req", "out_req");

        Self { coupled }
    }
}

xdevs::impl_coupled!(ExperimentalFrame);

pub struct Efp {
    coupled: Coupled,
}

impl Efp {
    pub fn new(name: &str, req_period: f64, proc_time: f64) -> Self {
        let mut coupled = Coupled::new(name);

        let ef = ExperimentalFrame::new("ef", req_period);
        let processor = Processor::new("p", proc_time);

        coupled.add_component(Box::new(ef));
        coupled.add_component(Box::new(processor));

        coupled.add_ic("ef", "out_req", "p", "in_req");
        coupled.add_ic("p", "out_res", "ef", "in_res");

        Self { coupled }
    }
}

xdevs::impl_coupled!(Efp);
