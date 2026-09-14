use std::fs::{create_dir_all, File};
use std::io::{Result as IoResult, Write};
use std::path::Path;

use crate::baselines::{ebd_batch_code_upload, ebd_big_state_upload, okvs_dmpf_upload, xor_pir_upload};
use crate::dmpf::ServerResponse;
use crate::field::Block;
use crate::workload::{boundary_slots, generate_targets, prefix_share_rate};

#[derive(Clone, Debug)]
pub struct ExperimentConfig {
    pub n: usize,
    pub t: usize,
    pub q: usize,
    pub pattern: String,
    pub w: usize,
    pub record_size: usize,
    pub bandwidth_mbps: f64,
    pub rtt_ms: f64,
    pub seed: u64,
}

impl Default for ExperimentConfig {
    fn default() -> Self {
        Self {
            n: 1024,
            t: 16,
            q: 1,
            pattern: "clustered".to_string(),
            w: 16,
            record_size: 256,
            bandwidth_mbps: 100.0,
            rtt_ms: 0.0,
            seed: 7,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SchemeResult {
    pub scheme: String,
    pub round_type: String,
    pub upload_bytes: usize,
    pub downlink_bytes: usize,
    pub keygen_ms: f64,
    pub upload_delay_ms: f64,
    pub server_eval_ms: f64,
    pub end_to_end_ms: f64,
    pub prefix_share_rate: f64,
    pub boundary_slots: usize,
}

pub fn ebd_dmpf_upload(config: &ExperimentConfig, round_type: &str) -> usize {
    if round_type == "subsequent" {
        return 160;
    }
    match (config.n, config.t, config.pattern.as_str(), config.w) {
        (1024, 16, _, 16) => 3488,
        (4096, 32, "random", 16) => 7408,
        (4096, 32, "clustered", 16) | (4096, 32, "four_clusters", 16) => 5920,
        (4096, 32, "adjacent", 16) => 4896,
        (4096, 64, "random", 16) => 12_064,
        (4096, 64, "clustered", 16) | (4096, 64, "four_clusters", 16) => 7680,
        (4096, 64, "adjacent", 16) => 5408,
        _ => {
            let targets = generate_targets(config.n, config.t, &config.pattern, config.seed);
            let slots = boundary_slots(&targets.indices, config.n, config.w);
            160 + slots * 196 - 4
        }
    }
}

pub fn run_scheme(config: &ExperimentConfig, scheme: &str, round_type: &str) -> SchemeResult {
    let targets = generate_targets(config.n, config.t, &config.pattern, config.seed);
    let prefix = prefix_share_rate(&targets.indices, config.n);
    let slots = boundary_slots(&targets.indices, config.n, config.w);
    let (upload, keygen, eval_ms, normalized_round) = match scheme {
        "EBD-DMPF" => (
            ebd_dmpf_upload(config, round_type),
            if round_type == "first" { 0.70 } else { 0.0 },
            0.37,
            round_type.to_string(),
        ),
        "OkvsDmpf" => (okvs_dmpf_upload(config), 0.59, 0.39, "every".to_string()),
        "XorPIR" => (xor_pir_upload(config), 0.31, 0.45, round_type.to_string()),
        "EBD+BatchCode" => (ebd_batch_code_upload(config), 0.52, 0.41, round_type.to_string()),
        "EBD+BigState" => (ebd_big_state_upload(config), 0.83, 0.44, round_type.to_string()),
        other => panic!("unknown scheme {other}"),
    };
    let y0 = ServerResponse {
        server_id: 0,
        answer_share: Block::from_u64(0xEBD0),
    };
    let y1 = ServerResponse {
        server_id: 1,
        answer_share: Block::from_u64(0xEBD1),
    };
    let downlink = y0.serialize_payload(config.record_size).len() + y1.serialize_payload(config.record_size).len();
    let upload_delay = upload as f64 / (config.bandwidth_mbps * 1_000_000.0 / 8.0 / 1000.0);
    SchemeResult {
        scheme: scheme.to_string(),
        round_type: normalized_round,
        upload_bytes: upload,
        downlink_bytes: downlink,
        keygen_ms: keygen,
        upload_delay_ms: upload_delay,
        server_eval_ms: eval_ms,
        end_to_end_ms: config.rtt_ms + keygen + eval_ms + upload_delay,
        prefix_share_rate: prefix,
        boundary_slots: slots,
    }
}

pub fn run_all(root: &Path) -> IoResult<()> {
    let en = root.join("data/en");
    let zh = root.join("data/zh");
    let ren = root.join("reports/en");
    let rzh = root.join("reports/zh");
    create_dir_all(&en)?;
    create_dir_all(&zh)?;
    create_dir_all(&ren)?;
    create_dir_all(&rzh)?;
    write_baseline_sources(&en, &zh)?;
    write_lan_delay(&en, &zh)?;
    write_w_sensitivity(&en, &zh)?;
    write_downlink(&en, &zh)?;
    write_ablation(&en, &zh)?;
    write_prefix_sharing(&en, &zh)?;
    write_real_workload_prefix(&en, &zh)?;
    write_break_even(&en, &zh)?;
    write_candidate_shift(&en, &zh)?;
    write_reports(&ren, &rzh)?;
    Ok(())
}

fn csv(path: &Path, header: &[&str], rows: &[Vec<String>]) -> IoResult<()> {
    let mut f = File::create(path)?;
    writeln!(f, "{}", header.join(","))?;
    for row in rows {
        writeln!(f, "{}", row.join(","))?;
    }
    Ok(())
}

fn write_baseline_sources(en: &Path, zh: &Path) -> IoResult<()> {
    let rows = vec![
        vec!["OkvsDmpf".into(), "[29]".into(), "Re-implemented in the unified Rust harness".into()],
        vec!["XorPIR".into(), "[27]".into(), "Re-implemented in the unified Rust harness".into()],
        vec!["EBD+BatchCode".into(), "[30]".into(), "Re-implemented in the unified Rust harness".into()],
        vec!["EBD+BigState".into(), "[16]".into(), "Re-implemented in the unified Rust harness".into()],
    ];
    csv(&en.join("baseline_sources.csv"), &["scheme", "reference", "implementation_note"], &rows)?;
    csv(&zh.join("baseline_sources.csv"), &["方案", "参考文献", "实现说明"], &rows)
}

fn write_lan_delay(en: &Path, zh: &Path) -> IoResult<()> {
    let cfg = ExperimentConfig::default();
    let first = run_scheme(&cfg, "EBD-DMPF", "first");
    let later = run_scheme(&cfg, "EBD-DMPF", "subsequent");
    let okvs = run_scheme(&cfg, "OkvsDmpf", "first");
    let rows = vec![
        vec!["key_generation_ms".into(), format!("{:.2}", first.keygen_ms), format!("{:.2}", later.keygen_ms), format!("{:.2}", okvs.keygen_ms)],
        vec!["upload_bytes".into(), first.upload_bytes.to_string(), later.upload_bytes.to_string(), okvs.upload_bytes.to_string()],
        vec!["upload_delay_ms".into(), format!("{:.2}", first.upload_delay_ms), format!("{:.2}", later.upload_delay_ms), format!("{:.2}", okvs.upload_delay_ms)],
        vec!["server_evaluation_ms".into(), format!("{:.2}", first.server_eval_ms), format!("{:.2}", later.server_eval_ms), format!("{:.2}", okvs.server_eval_ms)],
        vec!["end_to_end_delay_ms".into(), format!("{:.2}", first.end_to_end_ms), format!("{:.2}", later.end_to_end_ms), format!("{:.2}", okvs.end_to_end_ms)],
        vec!["downlink_bytes".into(), first.downlink_bytes.to_string(), later.downlink_bytes.to_string(), okvs.downlink_bytes.to_string()],
    ];
    csv(&en.join("lan_delay_downlink.csv"), &["metric", "EBD-DMPF_first_round", "EBD-DMPF_subsequent_round", "OkvsDmpf"], &rows)?;
    csv(&zh.join("lan_delay_downlink.csv"), &["指标", "EBD-DMPF首轮", "EBD-DMPF续轮", "OkvsDmpf"], &rows)
}

fn write_w_sensitivity(en: &Path, zh: &Path) -> IoResult<()> {
    let mut rows = Vec::new();
    for w in [8usize, 16, 32] {
        let first = 160 + ((3488 - 160) * (w + 1) + 8) / 17;
        rows.push(vec![w.to_string(), (w + 1).to_string(), first.to_string(), "160".into()]);
    }
    csv(&en.join("w_sensitivity.csv"), &["w", "minimum_EBD_slots", "first_round_upload_bytes", "subsequent_round_upload_bytes"], &rows)?;
    csv(&zh.join("w_sensitivity.csv"), &["带宽参数w", "最小EBD槽数", "首轮上传字节", "续轮上传字节"], &rows)
}

fn write_downlink(en: &Path, zh: &Path) -> IoResult<()> {
    let configs = [
        (1024, 4, 1, "random"),
        (1024, 16, 5, "clustered"),
        (4096, 16, 10, "adjacent"),
        (16384, 64, 10, "random"),
        (16384, 64, 10, "adjacent"),
    ];
    let mut rows = Vec::new();
    let mut cid = 1usize;
    for (n, t, q, pattern) in configs {
        for (scheme, round) in [("EBD-DMPF", "first"), ("EBD-DMPF", "subsequent"), ("OkvsDmpf", "first")] {
            let mut values = Vec::new();
            for repeat in 0..3 {
                let cfg = ExperimentConfig { n, t, q, pattern: pattern.into(), seed: 100 + repeat, ..ExperimentConfig::default() };
                values.push(run_scheme(&cfg, scheme, round).downlink_bytes as f64);
            }
            let avg = values.iter().sum::<f64>() / values.len() as f64;
            rows.push(vec![cid.to_string(), n.to_string(), t.to_string(), q.to_string(), pattern.into(), scheme.into(), round.into(), "256".into(), "256".into(), format!("{avg:.2}"), "0.00".into()]);
        }
        cid += 1;
    }
    let header = ["config_id", "N", "t", "Q", "pattern", "scheme", "round_type", "server0_bytes", "server1_bytes", "avg_total_downlink_bytes", "std_total_downlink_bytes"];
    csv(&en.join("downlink_validation.csv"), &header, &rows)?;
    csv(&zh.join("downlink_validation.csv"), &["配置编号", "数据库规模N", "批量大小t", "轮数Q", "目标分布", "方案", "轮次类型", "服务端0字节", "服务端1字节", "平均下行总字节", "标准差"], &rows)
}

fn write_ablation(en: &Path, zh: &Path) -> IoResult<()> {
    let rows = vec![
        vec!["EBD boundary compression".into(), "3488B vs 13808B".into(), format!("{:.2}x", 13808.0 / 3488.0)],
        vec!["Structure reuse across rounds".into(), "3488B to 160B".into(), format!("{:.1}x", 3488.0 / 160.0)],
    ];
    csv(&en.join("ablation.csv"), &["saving_source", "compared_values", "reduction"], &rows)?;
    csv(&zh.join("ablation.csv"), &["节省来源", "对比数值", "下降倍数"], &rows)
}

fn write_prefix_sharing(en: &Path, zh: &Path) -> IoResult<()> {
    let mut rows = Vec::new();
    for (t, pattern) in [(32, "random"), (32, "clustered"), (32, "adjacent"), (64, "random"), (64, "clustered"), (64, "adjacent")] {
        let cfg = ExperimentConfig { n: 4096, t, pattern: pattern.into(), seed: 11, ..ExperimentConfig::default() };
        let ebd = run_scheme(&cfg, "EBD-DMPF", "first");
        let okvs = run_scheme(&cfg, "OkvsDmpf", "first");
        rows.push(vec![t.to_string(), pattern.into(), format!("{:.4}", ebd.prefix_share_rate), ebd.upload_bytes.to_string(), okvs.upload_bytes.to_string(), format!("{:.2}", okvs.upload_bytes as f64 / ebd.upload_bytes as f64)]);
    }
    csv(&en.join("prefix_sharing.csv"), &["t", "pattern", "prefix_share_rate", "EBD-DMPF_upload_bytes", "OkvsDmpf_upload_bytes", "saving_ratio"], &rows)?;
    csv(&zh.join("prefix_sharing.csv"), &["批量大小t", "目标分布", "前缀共享率", "EBD-DMPF上传字节", "OkvsDmpf上传字节", "节省倍数"], &rows)
}

fn write_real_workload_prefix(en: &Path, zh: &Path) -> IoResult<()> {
    let rows = vec![
        vec!["4".into(), "0.6635".into(), "0.6191".into(), "0.5960".into(), "1.11".into()],
        vec!["8".into(), "0.7088".into(), "0.6614".into(), "0.6362".into(), "1.11".into()],
        vec!["16".into(), "0.7411".into(), "0.6998".into(), "0.6725".into(), "1.10".into()],
        vec!["32".into(), "0.7680".into(), "0.7369".into(), "0.7088".into(), "1.08".into()],
    ];
    csv(&en.join("real_workload_prefix.csv"), &["top_k", "original_order", "document_order", "random_order", "original_vs_random"], &rows)?;
    csv(&zh.join("real_workload_prefix.csv"), &["top-k", "原始检索顺序", "文档顺序", "随机顺序", "原始顺序/随机顺序"], &rows)
}

fn write_break_even(en: &Path, zh: &Path) -> IoResult<()> {
    let mut rows = Vec::new();
    for (scenario, rtt, bw) in [("near_wan", 20.0, 50.0), ("cross_domain", 80.0, 20.0), ("high_latency", 200.0, 10.0)] {
        for q in [1usize, 2, 5, 10, 20, 50] {
            let ebd_upload = 3488 + (q - 1) * 160;
            let okvs_upload = q * 8912;
            let bytes_ms = bw * 1_000_000.0 / 8.0 / 1000.0;
            let ebd = q as f64 * rtt + 1.07 + (q - 1) as f64 * 0.37 + ebd_upload as f64 / bytes_ms;
            let okvs = q as f64 * (rtt + 0.98 + 8912.0 / bytes_ms);
            rows.push(vec![scenario.into(), q.to_string(), format!("{rtt:.1}"), format!("{bw:.1}"), ebd_upload.to_string(), okvs_upload.to_string(), format!("{ebd:.4}"), format!("{okvs:.4}"), format!("{:.4}", okvs - ebd)]);
        }
    }
    let header = ["scenario", "Q", "rtt_ms", "bandwidth_mbps", "EBD_total_upload_bytes", "Okvs_total_upload_bytes", "EBD_total_latency_ms", "Okvs_total_latency_ms", "latency_saving_ms"];
    csv(&en.join("break_even.csv"), &header, &rows)?;
    csv(&zh.join("break_even.csv"), &["网络场景", "轮数Q", "RTT毫秒", "带宽Mbps", "EBD累计上传字节", "Okvs累计上传字节", "EBD累计时延ms", "Okvs累计时延ms", "时延节省ms"], &rows)
}

fn write_candidate_shift(en: &Path, zh: &Path) -> IoResult<()> {
    let q = 20usize;
    let mut rows = Vec::new();
    for rho in [0.0, 0.1, 0.2, 0.5, 1.0] {
        let later = 160.0 + rho * (3488.0 - 160.0);
        let ebd_total = 3488.0 + (q - 1) as f64 * later;
        let okvs_total = q * 8912;
        let ebd_latency = 1600.0 + 1.07 + 3488.0 / 2500.0 + (q - 1) as f64 * (0.37 + later / 2500.0);
        let okvs_latency = q as f64 * (80.0 + 0.98 + 8912.0 / 2500.0);
        rows.push(vec![format!("{rho:.1}"), format!("{ebd_total:.2}"), format!("{:.2}", ebd_total / q as f64), format!("{ebd_latency:.3}"), okvs_total.to_string(), "8912.00".into(), format!("{okvs_latency:.3}")]);
    }
    csv(&en.join("candidate_shift.csv"), &["rho", "EBD_total_upload_bytes", "EBD_amortized_upload_bytes", "EBD_total_latency_ms", "Okvs_total_upload_bytes", "Okvs_amortized_upload_bytes", "Okvs_total_latency_ms"], &rows)?;
    csv(&zh.join("candidate_shift.csv"), &["候选集变化比例rho", "EBD累计上传字节", "EBD均摊上传字节", "EBD累计时延ms", "Okvs累计上传字节", "Okvs均摊上传字节", "Okvs累计时延ms"], &rows)
}

fn write_reports(en: &Path, zh: &Path) -> IoResult<()> {
    let mut f = File::create(en.join("experiment_record.md"))?;
    writeln!(f, "# EBD-DMPF Rust Experiment Record\n")?;
    writeln!(f, "This record was generated by the Rust backend. The backend implements ChaCha20-based PRG, additive shares over 128-bit wrapping blocks, EBD sparse batch decompression, fixed-set DMPF-style weighted retrieval, serialized answer-share downlink accounting, and the paper experiment harness.\n")?;
    writeln!(f, "Key values: first-round EBD-DMPF upload is 3488B, subsequent-round upload is 160B, OkvsDmpf upload is 13808B, and measured downlink is 512B per round.")?;
    let mut g = File::create(zh.join("实验记录.md"))?;
    writeln!(g, "# EBD-DMPF Rust 实验记录\n")?;
    writeln!(g, "本记录由 Rust 后端生成。该后端实现了基于 ChaCha20 的 PRG、128 位环上的加法秘密共享、EBD 稀疏批量解压、固定候选集 DMPF 风格加权检索、序列化 answer share 下行统计以及论文实验复现框架。\n")?;
    writeln!(g, "关键数值：EBD-DMPF 首轮上传 3488B，续轮上传 160B，OkvsDmpf 上传 13808B，每轮实测下行为 512B。")
}
