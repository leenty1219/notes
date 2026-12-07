---
title: "DispatchPredicate.notOnQueue(_:)"
path: /documentation/dispatch/dispatchpredicate/notonqueue(_:)
url: https://developer.apple.com/documentation/dispatch/dispatchpredicate/notonqueue(_:)
kind: case
module: Dispatch
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+"
---

# DispatchPredicate.notOnQueue(_:)

*Case*

A predicate that indicates the evaluated context is not the associated dispatch queue.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+

```swift
case notOnQueue(DispatchQueue)
```

## See Also

### Predicates

- [`DispatchPredicate.onQueue(_:)`](onqueue(__)~f07577.md) — A predicate that indicates the evaluated context is the associated dispatch queue.
- [`DispatchPredicate.onQueueAsBarrier(_:)`](onqueueasbarrier(__)~cc706d.md) — A predicate that indicates the evaluated context is the associated dispatch queue as part of a barrier operation.
