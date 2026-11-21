# Localization

`assets/en.json`, `fr.json` and `rw.json` supply bundled render-time strings. The preference persists in SQLite; machine answer values do not change when language changes. The catalogs include all eleven questions, helper text and option labels.

These translations have **not been professionally or clinically reviewed**. Kinyarwanda and French review is pending. Some diagnostic, voice, timestamp, demo-body and model-status text still uses English. Full UI localization acceptance is therefore incomplete. NLLB conversion, native six-direction inference and message translation are implemented; unavailable inference preserves the original.

The 30-source-phrase regression manifest includes five explicit negations and seven quantities/durations/dates. Six-direction smoke execution and 60 actual outputs (30 English inputs into French and Kinyarwanda) are recorded. Human clinical semantic review is pending. It does not claim that English-only source fixtures test all six directions.
