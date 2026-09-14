from __future__ import annotations

BASELINE_SOURCES = {
    "OkvsDmpf": "[29]",
    "XorPIR": "[27]",
    "EBD+BatchCode": "[30]",
    "EBD+BigState": "[16]",
}


def baseline_source_statement() -> str:
    return (
        "OkvsDmpf, XorPIR, EBD+BatchCode, and EBD+BigState were re-implemented "
        "by us following the constructions described in [29], [27], [30], and "
        "[16], respectively, using the same database and network simulation "
        "harness as EBD-DMPF to ensure a fair comparison."
    )
