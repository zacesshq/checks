# Zacess SARIF

We use this small writer for SARIF 2.1.0 reports from the Zacess command line tools.

```rust
let mut log = zacess_sarif::Log::default();
log.add("contrast", "warning", "theme.json", "Check the cursor".into());
log.print("example");
```
