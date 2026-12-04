---
title: "CMBufferQueueGetFirstDecodeTimeStamp(_:)"
path: /documentation/coremedia/cmbufferqueuegetfirstdecodetimestamp(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuegetfirstdecodetimestamp(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueGetFirstDecodeTimeStamp(_:)

*Function*

Gets the decode timestamp of the first buffer in a buffer queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueGetFirstDecodeTimeStamp(_ queue: CMBufferQueue) -> CMTime
```

## Parameters

- `queue`: `CMBufferQueue` being interrogated.

## Return Value

The decode timestamp of the first buffer in the interrogated `CMBufferQueue`.

## Discussion

This API is is a faster alternative to [`CMBufferQueueIsEmpty(_:)`](cmbufferqueueisempty(__)~bba376.md),                but only gives the same answer if your queue is in decode order.                If the `getDecodeTimeStamp` callback is `NULL`, `kCMTimeInvalid` will                be returned.

## See Also

### Inspecting Duration and Timing

- [`CMBufferQueueGetDuration(_:)`](cmbufferqueuegetduration(__)~76a71e.md) — Gets the duration of a buffer queue.
- [`CMBufferQueueGetMinDecodeTimeStamp(_:)`](cmbufferqueuegetmindecodetimestamp(__)~76c118.md) — Gets the earliest decode timestamp of a buffer queue.
- [`CMBufferQueueGetMinPresentationTimeStamp(_:)`](cmbufferqueuegetminpresentationtimestamp(__)~27487f.md) — Gets the earliest presentation timestamp of a buffer queue.
- [`CMBufferQueueGetFirstPresentationTimeStamp(_:)`](cmbufferqueuegetfirstpresentationtimestamp(__)~e86ab4.md) — Gets the presentation timestamp of the first buffer in a buffer queue.
- [`CMBufferQueueGetEndPresentationTimeStamp(_:)`](cmbufferqueuegetendpresentationtimestamp(__)~e4cd39.md) — Gets the greatest end presentation timestamp of a buffer queue.
- [`CMBufferQueueGetMaxPresentationTimeStamp(_:)`](cmbufferqueuegetmaxpresentationtimestamp(__)~eaf575.md) — Gets the greatest presentation timestamp of a buffer queue.
- [`CMBufferQueueGetCallbacksForSampleBuffersSortedByOutputPTS()`](cmbufferqueuegetcallbacksforsamplebufferssortedbyoutputpts().md) — Returns a pointer to a structure that contains callbacks to sort sample buffers by output presentation timestamp.
- [`CMBufferQueueGetCallbacksForUnsortedSampleBuffers()`](cmbufferqueuegetcallbacksforunsortedsamplebuffers().md) — Returns a pointer to a callback structure for unsorted sample buffers.
