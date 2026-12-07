---
title: "CMSimpleQueue"
path: /documentation/coremedia/cmsimplequeue
url: https://developer.apple.com/documentation/coremedia/cmsimplequeue
kind: class
module: Core Media
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSimpleQueue

*Class*

A reference to an instance that provides a simple lockless queue of elements.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
class CMSimpleQueue
```

## Topics

### Managing Queues

- [`enqueue(_:)`](cmsimplequeue/enqueue(__)~79b204.md) — Enqueues an element in the queue.
- [`dequeue()`](cmsimplequeue/dequeue().md) — Dequeues an element from the queue.
- [`reset()`](cmsimplequeue/reset().md) — Resets the queue.

### Inspecting Queues

- [`head`](cmsimplequeue/head.md) — The head element in the queue.
- [`capacity`](cmsimplequeue/capacity.md) — The number of elements that a queue can hold.
- [`count`](cmsimplequeue/count.md) — The number of elements currently in the queue.
- [`fullness`](cmsimplequeue/fullness.md) — The fullness of a queue as a percentage of its capacity.

### Accessing the Type Identifier

- [`typeID`](cmsimplequeue/typeid.md) — The type identifier of sample buffer objects.

### Errors

- [`CMSimpleQueue.Error`](cmsimplequeue/error.md) — A structure that defines errors that queue operations can produce.

### Initializers

- [`init(referencing:)`](cmsimplequeue/init(referencing_)~e960e6.md)

### Type Aliases

- [`CMSimpleQueue.T`](cmsimplequeue/t.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
