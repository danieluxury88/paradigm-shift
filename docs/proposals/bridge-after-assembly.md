# Encounter proposal: Back to the bridge after the assembly

Last verified: 2026-11-29

This isolated Spanish console prototype extends the existing river bridge story. It reuses Hugo's crack count, Rosa's ferry, and Lola's clinic journey from the campaign examples. The player can begin with either Hugo's maintenance perspective or Rosa's access perspective. Their actions differ: inspect a dated maintenance record or walk the ferry access. Both routes expose the other perspective before a decision. The final choices show different effects on repair timing, access and uncertainty; none is framed as the morally correct answer. All added observations and outcomes are fictional sample data, not campaign policy or prototype balance values.

## Try it locally

From the repository root, run `cargo run --example puente_asamblea`. Choose a starting perspective, make the intermediate and assembly choices, then select “Sí, empezar de nuevo” to compare another route. The example is standalone and does not read or write campaign progress or save data.

## Proposed integration contract

Stable text IDs read/returned by the encounter:

- Encounter: `encuentro.puente_despues_asamblea`
- Discoveries read and returned when observed: `descubrimiento.grieta_43`, `descubrimiento.ruta_silla_ruedas`, `descubrimiento.cruce_temporal`
- Sample resource ID: `recurso.confianza_vecinal`
- Sample capability IDs: `capacidad.leer_grietas`, `capacidad.organizar_cruces`
- Decision IDs returned: `decision.cierre_con_transporte`, `decision.paso_limitado_inspeccion`, `decision.esperar_plan`

The encounter reports IDs and the selected decision; the future progress layer owns grants, spending and persistence. IDs are stable text keys, not an instruction to award or charge anything. Replaying emits the same IDs and must not duplicate a reward; progress should deduplicate grants by encounter (and any reward key). The example only displays a resource request and available sample capacities and never implements a point economy.
