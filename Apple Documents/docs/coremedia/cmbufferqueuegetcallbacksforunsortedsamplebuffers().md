---
title: "CMBufferQueueGetCallbacksForUnsortedSampleBuffers()"
path: /documentation/coremedia/cmbufferqueuegetcallbacksforunsortedsamplebuffers()
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuegetcallbacksforunsortedsamplebuffers()
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueGetCallbacksForUnsortedSampleBuffers()

*Function*

Returns a pointer to a callback structure for unsorted sample buffers.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueGetCallbacksForUnsortedSampleBuffers() -> UnsafePointer<CMBufferCallbacks>
```

## See Also

### Inspecting Duration and Timing

- [`CMBufferQueueGetDuration(_:)`](cmbufferqueuegetduration(__)~76a71e.md) — Gets the duration of a buffer queue.
- [`CMBufferQueueGetMinDecodeTimeStamp(_:)`](cmbufferqueuegetmindecodetimestamp(__)~76c118.md) — Gets the earliest decode timestamp of a buffer queue.
- [`CMBufferQueueGetFirstDecodeTimeStamp(_:)`](cmbufferqueuegetfirstdecodetimestamp(__)~6eca0d.md) — Gets the decode timestamp of the first buffer in a buffer queue.
- [`CMBufferQueueGetMinPresentationTimeStamp(_:)`](cmbufferqueuegetminpresentationtimestamp(__)~27487f.md) — Gets the earliest presentation timestamp of a buffer queue.
- [`CMBufferQueueGetFirstPresentationTimeStamp(_:)`](cmbufferqueuegetfirstpresentationtimestamp(__)~e86ab4.md) — Gets the presentation timestamp of the first buffer in a buffer queue.
- [`CMBufferQueueGetEndPresentationTimeStamp(_:)`](cmbufferqueuegetendpresentationtimestamp(__)~e4cd39.md) — Gets the greatest end presentation timestamp of a buffer queue.
- [`CMBufferQueueGetMaxPresentationTimeStamp(_:)`](cmbufferqueuegetmaxpresentationtimestamp(__)~eaf575.md) — Gets the greatest presentation timestamp of a buffer queue.
- [`CMBufferQueueGetCallbacksForSampleBuffersSortedByOutputPTS()`](cmbufferqueuegetcallbacksforsamplebufferssortedbyoutputpts().md) — Returns a pointer to a structure that contains callbacks to sort sample buffers by output presentation timestamp.
