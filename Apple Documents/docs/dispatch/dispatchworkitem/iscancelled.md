---
title: "isCancelled"
path: /documentation/dispatch/dispatchworkitem/iscancelled
url: https://developer.apple.com/documentation/dispatch/dispatchworkitem/iscancelled
kind: property
module: Dispatch
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS"
---

# isCancelled

*Instance Property*

A Boolean value indicating whether the work item has been canceled.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS, visionOS, watchOS

```swift
var isCancelled: Bool { get }
```

## Discussion

The value of this property is [`true`](../../swift/true.md) if the work item has been canceled.

## See Also

### Canceling a Work Item

- [`cancel()`](cancel().md) — Cancels the current work item asynchronously.
