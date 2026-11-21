# Offline and privacy

Normal UI, data and native inference require no hosted service. The runtime has no HTTP inference client. Downloads use Hugging Face during setup only. The developer credential remains in its original local file and is ignored; no token is embedded in source, assets, scripts or the app.

Records default to LocalAppData/UbuzimaAI on Windows and Library/Application Support/UbuzimaAI inside the iOS sandbox. SQLite is **not encrypted**. Media is normalized, hashed and stored locally. Exports contain sensitive records and should be handled as such. No real clinician transport or delivery receipt exists. All CHW replies are deterministic demo content. No fabricated diagnoses or classifier results are used.

Deleting a record removes its DB reference; media garbage collection and secure deletion are not yet implemented. iOS protected-file classes and backup exclusion still need implementation/verification. Do not use this prototype with real patient data until these limitations are addressed.
