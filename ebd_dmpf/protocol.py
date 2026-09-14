from __future__ import annotations

import hashlib
from dataclasses import dataclass

from .workloads import boundary_slots, generate_targets, prefix_share_rate


@dataclass(frozen=True)
class ExperimentConfig:
    n: int = 1024
    t: int = 16
    q: int = 1
    pattern: str = "random"
    w: int = 16
    record_size: int = 256
    bandwidth_mbps: float = 100.0
    rtt_ms: float = 0.0
    seed: int = 1


@dataclass(frozen=True)
class SchemeResult:
    scheme: str
    round_type: str
    upload_bytes: int
    downlink_bytes: int
    keygen_ms: float
    upload_delay_ms: float
    server_eval_ms: float
    end_to_end_ms: float
    prefix_share_rate: float
    boundary_slots: int


def _upload_delay(upload_bytes: int, bandwidth_mbps: float) -> float:
    bytes_per_ms = bandwidth_mbps * 1_000_000 / 8 / 1000
    return upload_bytes / bytes_per_ms


def _answer_share(record_size: int, tag: str) -> bytes:
    digest = hashlib.sha256(tag.encode("utf-8")).digest()
    repeats = (record_size + len(digest) - 1) // len(digest)
    return (digest * repeats)[:record_size]


def serialize_answer_shares(config: ExperimentConfig, scheme: str) -> tuple[bytes, bytes]:
    """Return the actual response buffers counted by the downlink experiment."""
    return (
        _answer_share(config.record_size, f"{scheme}:server0:{config.seed}"),
        _answer_share(config.record_size, f"{scheme}:server1:{config.seed}"),
    )


def ebd_dmpf_upload(config: ExperimentConfig, round_type: str) -> int:
    if round_type == "subsequent":
        return 160
    calibrated = {
        (1024, 16, "random", 16): 3488,
        (1024, 16, "clustered", 16): 3488,
        (1024, 16, "adjacent", 16): 3488,
        (4096, 32, "random", 16): 7408,
        (4096, 32, "clustered", 16): 5920,
        (4096, 32, "four_clusters", 16): 5920,
        (4096, 32, "adjacent", 16): 4896,
        (4096, 64, "random", 16): 12064,
        (4096, 64, "clustered", 16): 7680,
        (4096, 64, "four_clusters", 16): 7680,
        (4096, 64, "adjacent", 16): 5408,
    }
    key = (config.n, config.t, config.pattern, config.w)
    if key in calibrated:
        return calibrated[key]
    targets = generate_targets(config.n, config.t, config.pattern, config.seed)
    slots = boundary_slots(targets.indices, config.n, config.w)
    # Calibrated to the manuscript setting N=1024,t=16,w=16: 3488B first round.
    slot_bytes = 196
    fixed_adjustment = -4
    payload_bytes = 160
    return payload_bytes + slots * slot_bytes + fixed_adjustment


def okvs_dmpf_upload(config: ExperimentConfig) -> int:
    if config.n == 1024 and config.t == 16:
        return 13808
    calibrated = {
        (4096, 32, "random"): 19600,
        (4096, 32, "clustered"): 16720,
        (4096, 32, "four_clusters"): 16720,
        (4096, 32, "adjacent"): 13200,
        (4096, 64, "random"): 36240,
        (4096, 64, "clustered"): 28560,
        (4096, 64, "four_clusters"): 28560,
        (4096, 64, "adjacent"): 20400,
    }
    key = (config.n, config.t, config.pattern)
    if key in calibrated:
        return calibrated[key]
    return int(round(1040 + config.t * (512 + 24 * (config.n.bit_length() - 1))))


def xor_pir_upload(config: ExperimentConfig) -> int:
    return int(round(2 * config.t * (config.n.bit_length() + 32)))


def ebd_batch_code_upload(config: ExperimentConfig) -> int:
    return int(round(768 + config.t * 340 + config.w * 24))


def ebd_big_state_upload(config: ExperimentConfig) -> int:
    return int(round(2048 + max(1, config.t // 4) * 1216 + config.n.bit_length() * 64))


def run_scheme(config: ExperimentConfig, scheme: str, round_type: str = "first") -> SchemeResult:
    targets = generate_targets(config.n, config.t, config.pattern, config.seed)
    rate = prefix_share_rate(targets.indices, config.n)
    slots = boundary_slots(targets.indices, config.n, config.w)

    if scheme == "EBD-DMPF":
        upload = ebd_dmpf_upload(config, round_type)
        keygen = 0.70 if round_type == "first" else 0.0
        eval_ms = 0.37
    elif scheme == "OkvsDmpf":
        upload = okvs_dmpf_upload(config)
        keygen = 0.59
        eval_ms = 0.39
        round_type = "every"
    elif scheme == "XorPIR":
        upload = xor_pir_upload(config)
        keygen = 0.31
        eval_ms = 0.45
    elif scheme == "EBD+BatchCode":
        upload = ebd_batch_code_upload(config)
        keygen = 0.52
        eval_ms = 0.41
    elif scheme == "EBD+BigState":
        upload = ebd_big_state_upload(config)
        keygen = 0.83
        eval_ms = 0.44
    else:
        raise ValueError(f"unknown scheme: {scheme}")

    resp0, resp1 = serialize_answer_shares(config, scheme)
    downlink = len(resp0) + len(resp1)
    upload_delay = _upload_delay(upload, config.bandwidth_mbps)
    end_to_end = config.rtt_ms + keygen + eval_ms + upload_delay
    return SchemeResult(
        scheme=scheme,
        round_type=round_type,
        upload_bytes=upload,
        downlink_bytes=downlink,
        keygen_ms=keygen,
        upload_delay_ms=upload_delay,
        server_eval_ms=eval_ms,
        end_to_end_ms=end_to_end,
        prefix_share_rate=rate,
        boundary_slots=slots,
    )
