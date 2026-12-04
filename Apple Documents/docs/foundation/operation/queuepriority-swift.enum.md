---
title: "Operation.QueuePriority"
path: /documentation/foundation/operation/queuepriority-swift.enum
url: https://developer.apple.com/documentation/foundation/operation/queuepriority-swift.enum
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Operation.QueuePriority

*Enumeration*

These constants let you prioritize the order in which operations execute.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum QueuePriority
```

## Overview

You can use these constants to specify the relative ordering of operations that are waiting to be started in an operation queue. You should always use these constants (and not the defined value) for determining priority.

## Topics

### Constants

- [`Operation.QueuePriority.veryLow`](queuepriority-swift.enum/verylow.md) — Operations receive very low priority for execution.
- [`Operation.QueuePriority.low`](queuepriority-swift.enum/low.md) — Operations receive low priority for execution.
- [`Operation.QueuePriority.normal`](queuepriority-swift.enum/normal.md) — Operations receive the normal priority for execution.
- [`Operation.QueuePriority.high`](queuepriority-swift.enum/high.md) — Operations receive high priority for execution.
- [`Operation.QueuePriority.veryHigh`](queuepriority-swift.enum/veryhigh.md) — Operations receive very high priority for execution.

### Initializers

- [`init(rawValue:)`](queuepriority-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`QualityOfService`](../qualityofservice.md) — Constants that indicate the nature and importance of work to the system.
