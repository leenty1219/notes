---
title: "isExecuting"
path: /documentation/foundation/thread/isexecuting
url: https://developer.apple.com/documentation/foundation/thread/isexecuting
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isExecuting

*Instance Property*

A Boolean value that indicates whether the receiver is executing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isExecuting: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver is executing, otherwise [`false`](../../swift/false.md).

## See Also

### Determining the Thread’s Execution State

- [`isFinished`](isfinished.md) — A Boolean value that indicates whether the receiver has finished execution.
- [`isCancelled`](iscancelled.md) — A Boolean value that indicates whether the receiver is cancelled.
