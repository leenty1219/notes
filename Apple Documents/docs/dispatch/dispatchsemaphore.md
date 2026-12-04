---
title: "DispatchSemaphore"
path: /documentation/dispatch/dispatchsemaphore
url: https://developer.apple.com/documentation/dispatch/dispatchsemaphore
kind: class
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSemaphore

*Class*

An object that controls access to a resource across multiple execution contexts through use of a traditional counting semaphore.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class DispatchSemaphore
```

## Overview

A dispatch semaphore is an efficient implementation of a traditional counting semaphore. Dispatch semaphores call down to the kernel only when the calling thread needs to be blocked. If the calling semaphore does not need to block, no kernel call is made.

You increment a semaphore count by calling the [`signal()`](dispatchsemaphore/signal().md) method, and decrement a semaphore count by calling [`wait()`](dispatchsemaphore/wait().md) or one of its variants that specifies a timeout.

## Topics

### Creating a Semaphore

- [`init(value:)`](dispatchsemaphore/init(value_)~b6ddcf.md) — Creates new counting semaphore with an initial value.

### Signaling the Semaphore

- [`signal()`](dispatchsemaphore/signal().md) — Signals (increments) a semaphore.

### Blocking on the Semaphore

- [`wait()`](dispatchsemaphore/wait().md) — Waits for, or decrements, a semaphore.
- [`wait(timeout:)`](dispatchsemaphore/wait(timeout_)~97af03.md) — Waits for, or decrements, a semaphore.
- [`wait(wallTimeout:)`](dispatchsemaphore/wait(walltimeout_)~bf10fc.md) — Waits for, or decrements, a semaphore.

## Relationships

### Inherits From

- [`DispatchObject`](dispatchobject.md) — The base class for most dispatch types.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Task Synchronization

- [Dispatch Semaphore](dispatch-semaphore.md) — An object that controls access to a resource across multiple execution contexts through use of a traditional counting semaphore.
- [Dispatch Barrier](dispatch-barrier.md) — A synchronization point for tasks executing in a concurrent dispatch queue.
