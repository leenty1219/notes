---
title: "DispatchPredicate.onQueueAsBarrier(_:)"
path: /documentation/dispatch/dispatchpredicate/onqueueasbarrier(_:)
url: https://developer.apple.com/documentation/dispatch/dispatchpredicate/onqueueasbarrier(_:)
kind: case
module: Dispatch
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+"
---

# DispatchPredicate.onQueueAsBarrier(_:)

*Case*

A predicate that indicates the evaluated context is the associated dispatch queue as part of a barrier operation.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+

```swift
case onQueueAsBarrier(DispatchQueue)
```

## Discussion

For more information about barrier operations, see `[`barrier`](../dispatchworkitemflags/barrier.md)`.

## See Also

### Predicates

- [`DispatchPredicate.onQueue(_:)`](onqueue(__)~f07577.md) — A predicate that indicates the evaluated context is the associated dispatch queue.
- [`DispatchPredicate.notOnQueue(_:)`](notonqueue(__)~b1c50b.md) — A predicate that indicates the evaluated context is not the associated dispatch queue.
