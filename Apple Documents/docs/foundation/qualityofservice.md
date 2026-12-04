---
title: "QualityOfService"
path: /documentation/foundation/qualityofservice
url: https://developer.apple.com/documentation/foundation/qualityofservice
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# QualityOfService

*Enumeration*

Constants that indicate the nature and importance of work to the system.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum QualityOfService
```

## Overview

Work with higher quality of service classes receive more resources than work with lower quality of service classes whenever there’s resource contention.

## Topics

### Constants

- [`QualityOfService.userInteractive`](qualityofservice/userinteractive.md)
- [`QualityOfService.userInitiated`](qualityofservice/userinitiated.md)
- [`QualityOfService.utility`](qualityofservice/utility.md)
- [`QualityOfService.background`](qualityofservice/background.md)
- [`QualityOfService.default`](qualityofservice/default.md)

### Initializers

- [`init(rawValue:)`](qualityofservice/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`Operation.QueuePriority`](operation/queuepriority-swift.enum.md) — These constants let you prioritize the order in which operations execute.
