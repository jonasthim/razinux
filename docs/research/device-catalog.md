# Reference device catalog

The official `https://apps.razer.com/synapse/dashboard/AvailableDevices.json` was acquired on 2026-12-08, SHA-256 `5b905dc2f3de21d56ad9bdebb7a6c8fd98ecd17c198ab5e7bb71f5ae5e920fe4`. It declares 336 distinct product IDs. Middleware manifests were requested only for those IDs using the route recovered from the background-manager source.

335 manifests were acquired (2,476,280 bytes in total). Product 680's middleware manifest returned HTTP 404. Its row remains unknown. Every successful acquisition retains URL, SHA-256, byte count and build/version; raw manifests remain private analysis inputs.

[The catalog table](device-catalog.csv) contains all 336 entries. Names and icon-family labels are declared metadata, not tested capabilities. Product IDs are application catalog identifiers; receiver/BLE mappings are included only when declared. Do not infer physical USB identity for every entry from a catalog ID alone.

Observed icon families include mice, keyboards, keypads, systems, audio, speakers, earbuds, microphones, cameras, controllers, lighting/IoT, docks/accessories, monitors, cases, eGPUs and cooling/chair integrations. The icon labels are kept verbatim rather than silently dropping less common families.

Only the Naga Pro has a current Rust query diagnostic and initial Linux hardware observations. No other catalog row is implemented or verified by its inclusion here.
