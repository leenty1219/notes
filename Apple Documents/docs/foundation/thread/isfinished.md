---
title: "isFinished"
path: /documentation/foundation/thread/isfinished
url: https://developer.apple.com/documentation/foundation/thread/isfinished
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isFinished

*Instance Property*

A Boolean value that indicates whether the receiver has finished execution.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isFinished: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver has finished execution, otherwise [`false`](../../swift/false.md).

## See Also

### Determining the Thread’s Execution State

- [`isExecuting`](isexecuting.md) — A Boolean value that indicates whether the receiver is executing.
- [`isCancelled`](iscancelled.md) — A Boolean value that indicates whether the receiver is cancelled.
