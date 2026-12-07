---
title: "ProgressManager.Properties"
path: /documentation/foundation/progressmanager/properties
url: https://developer.apple.com/documentation/foundation/progressmanager/properties
kind: enum
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# ProgressManager.Properties

*Enumeration*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
@frozen enum Properties
```

## Topics

### Instance Properties

- [`completedByteCount`](properties/completedbytecount-swift.property.md) — The number of completed bytes.
- [`completedFileCount`](properties/completedfilecount-swift.property.md) — The number of completed files.
- [`estimatedTimeRemaining`](properties/estimatedtimeremaining-swift.property.md) — The amount of time remaining in the processing of files.
- [`throughput`](properties/throughput-swift.property.md) — The throughput, in bytes per second.
- [`totalByteCount`](properties/totalbytecount-swift.property.md) — The total number of bytes.
- [`totalFileCount`](properties/totalfilecount-swift.property.md) — The total number of files.

### Enumerations

- [`ProgressManager.Properties.CompletedByteCount`](properties/completedbytecount-swift.enum.md)
- [`ProgressManager.Properties.CompletedFileCount`](properties/completedfilecount-swift.enum.md)
- [`ProgressManager.Properties.EstimatedTimeRemaining`](properties/estimatedtimeremaining-swift.enum.md)
- [`ProgressManager.Properties.Throughput`](properties/throughput-swift.enum.md)
- [`ProgressManager.Properties.TotalByteCount`](properties/totalbytecount-swift.enum.md)
- [`ProgressManager.Properties.TotalFileCount`](properties/totalfilecount-swift.enum.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
