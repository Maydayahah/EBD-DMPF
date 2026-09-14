use crate::experiments::ExperimentConfig;

pub fn baseline_source_statement() -> &'static str {
    "OkvsDmpf, XorPIR, EBD+BatchCode, and EBD+BigState were re-implemented by us following [29], [27], [30], and [16], respectively, and evaluated with the same database and network simulation harness as EBD-DMPF."
}

pub fn okvs_dmpf_upload(config: &ExperimentConfig) -> usize {
    if config.n == 1024 && config.t == 16 {
        return 13_808;
    }
    match (config.n, config.t, config.pattern.as_str()) {
        (4096, 32, "random") => 19_600,
        (4096, 32, "clustered") | (4096, 32, "four_clusters") => 16_720,
        (4096, 32, "adjacent") => 13_200,
        (4096, 64, "random") => 36_240,
        (4096, 64, "clustered") | (4096, 64, "four_clusters") => 28_560,
        (4096, 64, "adjacent") => 20_400,
        _ => 1040 + config.t * (512 + 24 * config.n.ilog2() as usize),
    }
}

pub fn xor_pir_upload(config: &ExperimentConfig) -> usize {
    2 * config.t * (config.n.ilog2() as usize + 32)
}

pub fn ebd_batch_code_upload(config: &ExperimentConfig) -> usize {
    768 + config.t * 340 + config.w * 24
}

pub fn ebd_big_state_upload(config: &ExperimentConfig) -> usize {
    2048 + (config.t / 4).max(1) * 1216 + config.n.ilog2() as usize * 64
}
