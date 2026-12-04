---
title: "AVAssetExportSession.State"
path: /documentation/avfoundation/avassetexportsession/state
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/state
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# AVAssetExportSession.State

*Enumeration*

Constants that indicate the state of an export operation.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
enum State
```

## Topics

### States

- [`AVAssetExportSession.State.pending`](state/pending.md) — An export operation is currently pending.
- [`AVAssetExportSession.State.exporting(progress:)`](state/exporting(progress_)~b8211f.md) — An export session is currently exporting media.
- [`AVAssetExportSession.State.waiting`](state/waiting.md) — An export session is currently waiting.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitoring export progress

- [`states(updateInterval:)`](states(updateinterval_)~a5fdee.md) — Monitors the progress state of an export operation.
- [`AVAssetExportSession.Status`](status-swift.enum.md) — Values that indicate the state of an export session.
