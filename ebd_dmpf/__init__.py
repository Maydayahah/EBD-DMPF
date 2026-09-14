"""EBD-DMPF experiment harness.

This package implements the paper-level protocol and communication model used
to reproduce the EBD-DMPF evaluation tables. It is intentionally deterministic
so every experiment can be regenerated exactly from the repository.
"""

from .protocol import ExperimentConfig, SchemeResult, run_scheme

__all__ = ["ExperimentConfig", "SchemeResult", "run_scheme"]
