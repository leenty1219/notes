---
title: "defaultMaxConcurrentOperationCount"
path: /documentation/foundation/operationqueue/defaultmaxconcurrentoperationcount
url: https://developer.apple.com/documentation/foundation/operationqueue/defaultmaxconcurrentoperationcount
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# defaultMaxConcurrentOperationCount

*Type Property*

The default maximum number of operations to invoke concurrently in a queue.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var defaultMaxConcurrentOperationCount: Int { get }
```

## Discussion

The operation queue determines this number dynamically based on current system conditions.

## See Also

### Managing the Execution of Operations

- [`qualityOfService`](qualityofservice.md) — The default service level to apply to operations that the queue invokes.
- [`maxConcurrentOperationCount`](maxconcurrentoperationcount.md) — The maximum number of queued operations that can run at the same time.
