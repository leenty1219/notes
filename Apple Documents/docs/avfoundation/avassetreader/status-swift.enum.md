---
title: "AVAssetReader.Status"
path: /documentation/avfoundation/avassetreader/status-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avassetreader/status-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# AVAssetReader.Status

*Enumeration*

Values that represent the possible states of an asset reader.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
enum Status
```

## Overview

You determine an asset reader’s status using its [`status`](status-swift.property.md) property.

## Topics

### Status values

- [`AVAssetReader.Status.unknown`](status-swift.enum/unknown.md) — The asset reader is in an unknown state.
- [`AVAssetReader.Status.reading`](status-swift.enum/reading.md) — The asset reader is successfully reading samples from its asset.
- [`AVAssetReader.Status.completed`](status-swift.enum/completed.md) — The asset reader completes reading all samples within its specified time range.
- [`AVAssetReader.Status.failed`](status-swift.enum/failed.md) — The asset reader can no longer read samples from its asset because of an error.
- [`AVAssetReader.Status.cancelled`](status-swift.enum/cancelled.md) — The asset reader can no longer read samples because you canceled reading.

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

### Configuring reading

- [`timeRange`](timerange.md) — The time range within the asset to read.
- [`status`](status-swift.property.md) — The status of reading sample buffers from the asset.
- [`error`](error.md) — An error that describes the reason for a failure.
