---
title: "AVAssetExportSession.State.exporting(progress:)"
path: /documentation/avfoundation/avassetexportsession/state/exporting(progress:)
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/state/exporting(progress:)
kind: case
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# AVAssetExportSession.State.exporting(progress:)

*Case*

An export session is currently exporting media.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
case exporting(progress: Progress)
```

## Parameters

- `progress`: A value that indicates the completion percentage of the export operation.

## See Also

### States

- [`AVAssetExportSession.State.pending`](pending.md) — An export operation is currently pending.
- [`AVAssetExportSession.State.waiting`](waiting.md) — An export session is currently waiting.
