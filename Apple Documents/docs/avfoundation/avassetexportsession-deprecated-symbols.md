---
title: "Deprecated symbols"
path: /documentation/avfoundation/avassetexportsession-deprecated-symbols
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession-deprecated-symbols
kind: collectionGroup
module: AVFoundation
---

# Deprecated symbols

*API Collection*

Review unsupported symbols and their replacements.

## Topics

### Accessing export presets

- [`exportPresets(compatibleWith:)`](avassetexportsession/exportpresets(compatiblewith_)~ce8ec3.md) — Returns compatible export presets for the asset. *(deprecated)*

### Configuring output

- [`outputURL`](avassetexportsession/outputurl.md) — A URL where an asset export session writes its output. *(deprecated)*
- [`outputFileType`](avassetexportsession/outputfiletype.md) — The file type of the output an asset export session writes. *(deprecated)*

### Exporting media

- [`exportAsynchronously(completionHandler:)`](avassetexportsession/exportasynchronously(completionhandler_)~947e24.md) — Starts the asynchronous execution of an export session. *(deprecated)*
- [`cancelExport()`](avassetexportsession/cancelexport().md) — Cancels the execution of an export session. *(deprecated)*

### Monitoring export progress

- [`status`](avassetexportsession/status-swift.property.md) — The status of the export session. *(deprecated)*
- [`progress`](avassetexportsession/progress.md) — A value that indicates the progress of the export. *(deprecated)*
- [`error`](avassetexportsession/error.md) — An optional error object. *(deprecated)*

### Estimating file length and duration

- [`estimatedOutputFileLength`](avassetexportsession/estimatedoutputfilelength.md) — The estimated length of the exported file, in bytes. *(deprecated)*

### Estimating duration

- [`maxDuration`](avassetexportsession/maxduration.md) — Provides an estimate of the maximum duration of the exported media. *(deprecated)*
