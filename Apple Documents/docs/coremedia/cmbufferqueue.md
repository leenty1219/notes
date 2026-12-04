---
title: "CMBufferQueue"
path: /documentation/coremedia/cmbufferqueue
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue
kind: class
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueue

*Class*

A reference to a buffer queue instance.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
class CMBufferQueue
```

## Overview

A `CMBufferQueue` is a queue of timed buffers backed by a Core Foundation object.

## Topics

### Managing a Queue

- [`enqueue(_:)`](cmbufferqueue/enqueue(__)~79b204.md) — Enqueues a buffer to the queue.
- [`dequeue()`](cmbufferqueue/dequeue().md) — Dequeues a buffer from the queue.
- [`dequeueIfDataReady()`](cmbufferqueue/dequeueifdataready().md) — Dequeues a buffer from the queue, if it’s ready.
- [`markEndOfData()`](cmbufferqueue/markendofdata().md) — Marks a buffer as being at the end of its data.
- [`reset()`](cmbufferqueue/reset().md) — Empties the queue and resets its end-of-data state.
- [`reset(_:)`](cmbufferqueue/reset(__)~4ecefc.md) — Resets a buffer with a callback block.

### Managing Triggers

- [`installTrigger(condition:_:)`](cmbufferqueue/installtrigger(condition___)~723faa.md) — Installs a trigger on the queue.
- [`removeTrigger(_:)`](cmbufferqueue/removetrigger(__)~70f806.md) — Removes a trigger from the queue.
- [`testTrigger(_:)`](cmbufferqueue/testtrigger(__)~26bd34.md) — Tests a trigger condition.
- [`CMBufferQueue.TriggerToken`](cmbufferqueue/triggertoken.md) — A type alias for a trigger token.
- [`CMBufferQueue.TriggerCondition`](cmbufferqueue/triggercondition.md) — An enumeration of trigger conditions.

### Inspecting Duration and Timing

- [`duration`](cmbufferqueue/duration.md) — The sum of all durations of buffers in the queue.
- [`totalSize`](cmbufferqueue/totalsize.md) — The total size of all buffers in the queue.
- [`firstDecodeTimeStamp`](cmbufferqueue/firstdecodetimestamp.md) — The decode timestamp of the first buffer in the queue.
- [`firstPresentationTimeStamp`](cmbufferqueue/firstpresentationtimestamp.md) — The presentation timestamp of the first buffer in the queue.
- [`endPresentationTimeStamp`](cmbufferqueue/endpresentationtimestamp.md) — The greatest end presentation timestamp.
- [`minDecodeTimeStamp`](cmbufferqueue/mindecodetimestamp.md) — The earliest decode timestamp.
- [`minPresentationTimeStamp`](cmbufferqueue/minpresentationtimestamp.md) — The earliest presentation timestamp.
- [`maxPresentationTimeStamp`](cmbufferqueue/maxpresentationtimestamp.md) — The greatest presentation timestamp.

### Inspecting a Queue

- [`isEmpty`](cmbufferqueue/isempty.md) — A Boolean value that indicates whether the queue contains buffers.
- [`bufferCount`](cmbufferqueue/buffercount.md) — The count of buffers in the queue.
- [`head`](cmbufferqueue/head.md) — The element at the head of the queue.
- [`containsEndOfData`](cmbufferqueue/containsendofdata.md) — A Boolean value that indicates whether the buffer has its end-of-data state set.
- [`isAtEndOfData`](cmbufferqueue/isatendofdata.md) — A Boolean value that indicates whether that queue is at the end of its data.

### Validating a Queue

- [`setValidationHandler(_:)`](cmbufferqueue/setvalidationhandler(__)~e26723.md) — Sets validation handler for the queue to call before enqueuing buffers.

### Accessing Buffers

- [`buffers`](cmbufferqueue/buffers-swift.property.md) — The buffers that the queue contains.

### Accessing the Type Identifier

- [`typeID`](cmbufferqueue/typeid.md) — The type identifier for this object.

### Data Types

- [`CMBufferQueue.Buffers`](cmbufferqueue/buffers-swift.struct.md) — A sequence of `CMBuffer`s.
- [`CMBufferQueue.Handlers`](cmbufferqueue/handlers.md)
- [`CMBufferQueue.Error`](cmbufferqueue/error.md)

### Initializers

- [`init(referencing:)`](cmbufferqueue/init(referencing_)~e960e6.md)

### Type Aliases

- [`CMBufferQueue.T`](cmbufferqueue/t.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
