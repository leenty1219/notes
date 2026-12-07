---
title: "CMBufferGetBooleanCallback"
path: /documentation/coremedia/cmbuffergetbooleancallback
url: https://developer.apple.com/documentation/coremedia/cmbuffergetbooleancallback
kind: typealias
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferGetBooleanCallback

*Type Alias*

Callback that returns a Boolean value from a `CMBuffer`.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMBufferGetBooleanCallback = (CMBuffer, UnsafeMutableRawPointer?) -> DarwinBoolean
```

## Discussion

There is one callback of this type that can be provided to `Creating Buffer Queues`: `isDataReady` (optional).

### Callback Parameters

- **buf**: The buffer being interrogated.
- **refcon**: The contextual data from the client (which may be `NULL`).

## See Also

### Properties

- [`compare`](cmbuffercallbacks/compare.md) — This callback is called multiple times from [`CMBufferQueueEnqueue(_:buffer:)`](cmbufferqueueenqueue(__buffer_)~8aede3.md), to perform an insertion sort.
- [`CMBufferCompareCallback`](cmbuffercomparecallback.md) — Callback that compares one `CMBuffer` with another.
- [`CMBufferGetTimeCallback`](cmbuffergettimecallback.md) — Callback that returns a `CMTime` from a `CMBuffer`.
- [`dataBecameReadyNotification`](cmbuffercallbacks/databecamereadynotification.md) — If triggers of type `kCMBufferQueueTrigger_WhenDataBecomesReady` are installed, the queue will listen for this notification on the head buffer.
- [`getDecodeTimeStamp`](cmbuffercallbacks/getdecodetimestamp.md) — Client callback that returns a `CMTime` from a `CMBuffer`.
- [`getDuration`](cmbuffercallbacks/getduration.md) — This callback is called (once) during enqueue and dequeue operations to update the total duration of the queue.
- [`getPresentationTimeStamp`](cmbuffercallbacks/getpresentationtimestamp.md) — Client callback that returns a `CMTime` from a `CMBuffer`.
- [`getSize`](cmbuffercallbacks/getsize.md)
- [`isDataReady`](cmbuffercallbacks/isdataready.md) — This callback is called from [`CMBufferQueueDequeueIfDataReady(_:)`](cmbufferqueuedequeueifdataready(__)~718535.md), to ask if the buffer that is about to be dequeued is ready.
- [`refcon`](cmbuffercallbacks/refcon.md) — Contextual data to be passed to all callbacks.
- [`version`](cmbuffercallbacks/version.md) — The callback version.
