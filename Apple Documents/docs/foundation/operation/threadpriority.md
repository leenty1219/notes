---
title: "threadPriority"
path: /documentation/foundation/operation/threadpriority
url: https://developer.apple.com/documentation/foundation/operation/threadpriority
kind: property
module: Foundation
platforms: "iOS 4.0+ (deprecated 8.0), iPadOS 4.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# threadPriority

*Instance Property*

The thread priority to use when executing the operation

**Availability:** iOS 4.0+ (deprecated 8.0), iPadOS 4.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
var threadPriority: Double { get set }
```

## See Also

### Configuring the Execution Priority

- [`qualityOfService`](qualityofservice.md) — The relative amount of importance for granting system resources to the operation.
- [`queuePriority`](queuepriority-swift.property.md) — The execution priority of the operation in an operation queue.
