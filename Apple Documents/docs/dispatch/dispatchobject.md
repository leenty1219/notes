---
title: "DispatchObject"
path: /documentation/dispatch/dispatchobject
url: https://developer.apple.com/documentation/dispatch/dispatchobject
kind: class
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchObject

*Class*

The base class for most dispatch types.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class DispatchObject
```

## Overview

There are many types of dispatch objects, including [`DispatchQueue`](dispatchqueue.md), [`DispatchGroup`](dispatchgroup.md), and [`DispatchSource`](dispatchsource.md). The base dispatch object interfaces allow you to manage memory, pause and resume execution, define object context, log task data, and more.

## Topics

### Activating, Suspending, and Resuming

- [`activate()`](dispatchobject/activate().md) — Activates the dispatch object.
- [`resume()`](dispatchobject/resume().md) — Resumes the invocation of block objects on a dispatch object.
- [`suspend()`](dispatchobject/suspend().md) — Suspends the invocation of block objects on a dispatch object.

### Changing the Assigned Target Queue

- [`setTarget(queue:)`](dispatchobject/settarget(queue_)~e15891.md) — Specifies the dispatch queue on which to perform work associated with the current object.

## Relationships

### Inherits From

- [`OS_object`](../os/os_object.md)

### Inherited By

- [`DispatchGroup`](dispatchgroup.md) — A group of tasks that you monitor as a single unit.
- [`DispatchIO`](dispatchio.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [`DispatchQueue`](dispatchqueue.md) — An object that manages the execution of tasks serially or concurrently on your app’s main thread or on a background thread.
- [`DispatchSemaphore`](dispatchsemaphore.md) — An object that controls access to a resource across multiple execution contexts through use of a traditional counting semaphore.
- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Dispatch Objects

- [`DispatchPredicate`](dispatchpredicate.md) — Logical conditions to evaluate within a given execution context.
- [`dispatchPrecondition(condition:)`](dispatchprecondition(condition_)~a0065f.md) — Checks a dispatch condition necessary for further execution.
- [Dispatch Objects](dispatch-objects.md) — The basic behaviors supported by all dispatch types.
