# M2 expansion — Map selection and historical geography

The game uses named-target map selection. The [gameplay expansion](https://github.com/gabrielezed/SardiniaGuesser/pull/3) extends the [M2 Classic baseline](m2-classic-mode.md).

| Milestone | Current gate |
| --- | --- |
| M2A | PASS — Classic selects by stable ID with a scope-based camera and explicit feedback. |
| M2B | PASS — Borders prompts for neighbouring municipalities one at a time using the existing 1,062-relationship graph. |
| M2C | PASS — Version 1.0.0 classifies 377 municipalities into 42 conventional subregions. Independent regeneration reproduced the asset from the same contemporary ISTAT municipal boundaries. |
| M2D | PASS — Historical and Subregions are included in ordinary builds. Headless desktop and phone-size verification exercised all four modes. |
| Native acceptance | Windows and signed ARM64 Android builds are ready for owner playtest. Physical device verification is pending. |

See the [classification methodology](../specifications/historical-geography.md) and [handoff](../agents/handoff.md).
