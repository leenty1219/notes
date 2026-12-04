---
title: "getPresentationTimeStamp"
path: /documentation/coremedia/cmbuffercallbacks/getpresentationtimestamp
url: https://developer.apple.com/documentation/coremedia/cmbuffercallbacks/getpresentationtimestamp
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# getPresentationTimeStamp

*Instance Property*

Client callback that returns a `CMTime` from a `CMBuffer`.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
var getPresentationTimeStamp: CMBufferGetTimeCallback?
```

## Discussion

This callback is called from once [`CMBufferQueueGetFirstPresentationTimeStamp(_:)`](../cmbufferqueuegetfirstpresentationtimestamp(__)~e86ab4.md) and multiple times from [`CMBufferQueueGetMinPresentationTimeStamp(_:)`](../cmbufferqueuegetminpresentationtimestamp(__)~27487f.md).

It should return the presentation timestamp of the buffer.  If there are multiple samples in the buffer, this callback should return the minimum presentation timestamp in the buffer.

This can be `NULL` ([`CMBufferQueueGetFirstPresentationTimeStamp(_:)`](../cmbufferqueuegetfirstpresentationtimestamp(__)~e86ab4.md) and [`CMBufferQueueGetMinPresentationTimeStamp(_:)`](../cmbufferqueuegetminpresentationtimestamp(__)~27487f.md) will return `kCMTimeInvalid`).

## See Also

### Properties

- [`compare`](compare.md) — This callback is called multiple times from [`CMBufferQueueEnqueue(_:buffer:)`](../cmbufferqueueenqueue(__buffer_)~8aede3.md), to perform an insertion sort.
- [`CMBufferCompareCallback`](../cmbuffercomparecallback.md) — Callback that compares one `CMBuffer` with another.
- [`CMBufferGetBooleanCallback`](../cmbuffergetbooleancallback.md) — Callback that returns a Boolean value from a `CMBuffer`.
- [`CMBufferGetTimeCallback`](../cmbuffergettimecallback.md) — Callback that returns a `CMTime` from a `CMBuffer`.
- [`dataBecameReadyNotification`](databecamereadynotification.md) — If triggers of type `kCMBufferQueueTrigger_WhenDataBecomesReady` are installed, the queue will listen for this notification on the head buffer.
- [`getDecodeTimeStamp`](getdecodetimestamp.md) — Client callback that returns a `CMTime` from a `CMBuffer`.
- [`getDuration`](getduration.md) — This callback is called (once) during enqueue and dequeue operations to update the total duration of the queue.
- [`getSize`](getsize.md)
- [`isDataReady`](isdataready.md) — This callback is called from [`CMBufferQueueDequeueIfDataReady(_:)`](../cmbufferqueuedequeueifdataready(__)~718535.md), to ask if the buffer that is about to be dequeued is ready.
- [`refcon`](refcon.md) — Contextual data to be passed to all callbacks.
- [`version`](version.md) — The callback version.
