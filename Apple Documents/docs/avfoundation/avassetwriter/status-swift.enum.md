---
title: "AVAssetWriter.Status"
path: /documentation/avfoundation/avassetwriter/status-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/status-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# AVAssetWriter.Status

*Enumeration*

Values that indicate the state of an asset writer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
enum Status
```

## Topics

### Status values

- [`AVAssetWriter.Status.unknown`](status-swift.enum/unknown.md) — The asset writer’s status isn’t known.
- [`AVAssetWriter.Status.writing`](status-swift.enum/writing.md) — The asset writer is writing.
- [`AVAssetWriter.Status.completed`](status-swift.enum/completed.md) — The asset writer finishes writing successfully.
- [`AVAssetWriter.Status.failed`](status-swift.enum/failed.md) — The asset writer fails to write the output file.
- [`AVAssetWriter.Status.cancelled`](status-swift.enum/cancelled.md) — The asset writer canceled the writing operation.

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

### Inspecting writing status

- [`status`](status-swift.property.md) — The status of writing samples to the output file.
- [`error`](error.md) — An error object that describes an asset-writing failure.
