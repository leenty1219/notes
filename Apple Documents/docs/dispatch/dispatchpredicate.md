---
title: "DispatchPredicate"
path: /documentation/dispatch/dispatchpredicate
url: https://developer.apple.com/documentation/dispatch/dispatchpredicate
kind: enum
module: Dispatch
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+"
---

# DispatchPredicate

*Enumeration*

Logical conditions to evaluate within a given execution context.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 3.0+

```swift
enum DispatchPredicate
```

## Overview

You use dispatch predicates with the [`dispatchPrecondition(condition:)`](dispatchprecondition(condition_)~a0065f.md) method.

## Topics

### Predicates

- [`DispatchPredicate.onQueue(_:)`](dispatchpredicate/onqueue(__)~f07577.md) — A predicate that indicates the evaluated context is the associated dispatch queue.
- [`DispatchPredicate.onQueueAsBarrier(_:)`](dispatchpredicate/onqueueasbarrier(__)~cc706d.md) — A predicate that indicates the evaluated context is the associated dispatch queue as part of a barrier operation.
- [`DispatchPredicate.notOnQueue(_:)`](dispatchpredicate/notonqueue(__)~b1c50b.md) — A predicate that indicates the evaluated context is not the associated dispatch queue.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Dispatch Objects

- [`DispatchObject`](dispatchobject.md) — The base class for most dispatch types.
- [`dispatchPrecondition(condition:)`](dispatchprecondition(condition_)~a0065f.md) — Checks a dispatch condition necessary for further execution.
- [Dispatch Objects](dispatch-objects.md) — The basic behaviors supported by all dispatch types.
