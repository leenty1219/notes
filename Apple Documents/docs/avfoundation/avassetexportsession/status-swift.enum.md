---
title: "AVAssetExportSession.Status"
path: /documentation/avfoundation/avassetexportsession/status-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/status-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# AVAssetExportSession.Status

*Enumeration*

Values that indicate the state of an export session.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
enum Status
```

## Topics

### Status values

- [`AVAssetExportSession.Status.unknown`](status-swift.enum/unknown.md) — The session status is unknown.
- [`AVAssetExportSession.Status.waiting`](status-swift.enum/waiting.md) — The session is waiting to export more data.
- [`AVAssetExportSession.Status.exporting`](status-swift.enum/exporting.md) — The export is in progress.
- [`AVAssetExportSession.Status.completed`](status-swift.enum/completed.md) — The export completes successfully.
- [`AVAssetExportSession.Status.failed`](status-swift.enum/failed.md) — The export fails.
- [`AVAssetExportSession.Status.cancelled`](status-swift.enum/cancelled.md) — You canceled the export.

### Initializers

- [`init(rawValue:)`](status-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitoring export progress

- [`states(updateInterval:)`](states(updateinterval_)~a5fdee.md) — Monitors the progress state of an export operation.
- [`AVAssetExportSession.State`](state.md) — Constants that indicate the state of an export operation.
