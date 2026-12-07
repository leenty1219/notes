---
title: "CMBufferCallbacks"
path: /documentation/coremedia/cmbuffercallbacks
url: https://developer.apple.com/documentation/coremedia/cmbuffercallbacks
kind: struct
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferCallbacks

*Structure*

A structure that stores the callbacks that perform buffer operations.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMBufferCallbacks
```

## Overview

With the exception of `isDataReady`, all these callbacks must always return the same result for the same arguments.

A buffer’s duration, timestamps, or position relative to other buffers must not appear to change while it is in the queue. Once `isDataReady` has returned true for a given `CMBuffer`, it must always return true for that `CMBuffer`.

Durations must always be positive.

## Topics

### Properties

- [`compare`](cmbuffercallbacks/compare.md) — This callback is called multiple times from [`CMBufferQueueEnqueue(_:buffer:)`](cmbufferqueueenqueue(__buffer_)~8aede3.md), to perform an insertion sort.
- [`CMBufferCompareCallback`](cmbuffercomparecallback.md) — Callback that compares one `CMBuffer` with another.
- [`CMBufferGetBooleanCallback`](cmbuffergetbooleancallback.md) — Callback that returns a Boolean value from a `CMBuffer`.
- [`CMBufferGetTimeCallback`](cmbuffergettimecallback.md) — Callback that returns a `CMTime` from a `CMBuffer`.
- [`dataBecameReadyNotification`](cmbuffercallbacks/databecamereadynotification.md) — If triggers of type `kCMBufferQueueTrigger_WhenDataBecomesReady` are installed, the queue will listen for this notification on the head buffer.
- [`getDecodeTimeStamp`](cmbuffercallbacks/getdecodetimestamp.md) — Client callback that returns a `CMTime` from a `CMBuffer`.
- [`getDuration`](cmbuffercallbacks/getduration.md) — This callback is called (once) during enqueue and dequeue operations to update the total duration of the queue.
- [`getPresentationTimeStamp`](cmbuffercallbacks/getpresentationtimestamp.md) — Client callback that returns a `CMTime` from a `CMBuffer`.
- [`getSize`](cmbuffercallbacks/getsize.md)
- [`isDataReady`](cmbuffercallbacks/isdataready.md) — This callback is called from [`CMBufferQueueDequeueIfDataReady(_:)`](cmbufferqueuedequeueifdataready(__)~718535.md), to ask if the buffer that is about to be dequeued is ready.
- [`refcon`](cmbuffercallbacks/refcon.md) — Contextual data to be passed to all callbacks.
- [`version`](cmbuffercallbacks/version.md) — The callback version.

### Initializers

- [`init(version:refcon:getDecodeTimeStamp:getPresentationTimeStamp:getDuration:isDataReady:compare:dataBecameReadyNotification:getSize:)`](cmbuffercallbacks/init(version_refcon_getdecodetimestamp_getpresentationtimestamp_getduration_isdataready_compare_databecamereadynotificat~d034db.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Creating a Queue

- [`CMBufferQueueCreateWithHandlers(_:_:_:_:)`](cmbufferqueuecreatewithhandlers(________)~cf3e8e.md) — Creates a buffer queue with handlers to inspect buffers.
- [`CMBufferQueueCreate(allocator:capacity:callbacks:queueOut:)`](cmbufferqueuecreate(allocator_capacity_callbacks_queueout_)~709bdc.md) — Creates a buffer queue with callbacks to inspect buffers.
