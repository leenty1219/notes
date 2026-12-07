---
title: "AVSampleBufferVideoRenderer"
path: /documentation/avfoundation/avsamplebuffervideorenderer
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer
kind: class
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# AVSampleBufferVideoRenderer

*Class*

An object that enqueues video sample buffers for rendering.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
class AVSampleBufferVideoRenderer
```

## Topics

### Flushing the renderer

- [`requiresFlushToResumeDecoding`](avsamplebuffervideorenderer/requiresflushtoresumedecoding.md) — A Boolean value that Indicates whether the renderer requires flushing to continue decoding frames. *(deprecated)*
- [`requiresFlushToResumeDecodingDidChangeNotification`](avsamplebuffervideorenderer/requiresflushtoresumedecodingdidchangenotification.md) — A notification that indicates that the video renderer requires flushing to continue rendering sample buffers. *(deprecated)*
- [`AVSampleBufferVideoRendererRequiresFlushToResumeDecodingDidChangeNotificationRequiresFlushKey`](avsamplebuffervideorendererrequiresflushtoresumedecodingdidchangenotificationrequiresflushkey.md) *(deprecated)*
- [`flush(removingDisplayedImage:completionHandler:)`](avsamplebuffervideorenderer/flush(removingdisplayedimage_completionhandler_)~a5a6ab.md) — Tells the video renderer to discard pending enqueued sample buffers. *(deprecated)*

### Setting presentation time expectations

- [`presentationTimeExpectation`](avsamplebuffervideorenderer/presentationtimeexpectation-swift.property.md)
- [`AVSampleBufferVideoRenderer.PresentationTimeExpectation`](avsamplebuffervideorenderer/presentationtimeexpectation-swift.enum.md) — Options that specify the expected presentation time stamps of enqueue samples.

### Inspecting the status

- [`status`](avsamplebuffervideorenderer/status.md) — A status value that indicates whether this object can enqueue and render sample buffers. *(deprecated)*
- [`error`](avsamplebuffervideorenderer/error.md) — An object the describes the error that caused the rendering failure. *(deprecated)*

### Accessing the pixel buffer

- [`displayedPixelBuffer()`](avsamplebuffervideorenderer/displayedpixelbuffer().md)
- [`recommendedPixelBufferAttributes`](avsamplebuffervideorenderer/recommendedpixelbufferattributes-6zrqb.md) — Recommended pixel buffer attributes for optimal performance when using CMSampleBuffers containing CVPixelbuffers.

### Handling decode failures

- [`didFailToDecodeNotification`](avsamplebuffervideorenderer/didfailtodecodenotification.md) — A notification that indicates the video renderer fails to decode a sample buffer. *(deprecated)*
- [`didFailToDecodeNotificationErrorKey`](avsamplebuffervideorenderer/didfailtodecodenotificationerrorkey.md) — A key to retrieve an error object that provides the details of the failure. *(deprecated)*

### Capturing performance metrics

- [`loadVideoPerformanceMetrics(completionHandler:)`](avsamplebuffervideorenderer/loadvideoperformancemetrics(completionhandler_)~a85274.md)

### Classes

- [`AVSampleBufferVideoRenderer.Receiver`](avsamplebuffervideorenderer/receiver.md)

### Instance Properties

- [`hasSufficientMediaDataForReliablePlaybackStart`](avsamplebuffervideorenderer/hassufficientmediadataforreliableplaybackstart.md) — Indicates whether the enqueued media data meets the renderer’s preroll level. *(deprecated)*
- [`isReadyForMoreMediaData`](avsamplebuffervideorenderer/isreadyformoremediadata.md) — Indicates the readiness of the receiver to accept more sample buffers. *(deprecated)*

### Instance Methods

- [`enqueue(_:)`](avsamplebuffervideorenderer/enqueue(__)~79b204.md) — Sends a sample buffer in order to render its contents. *(deprecated)*
- [`flush()`](avsamplebuffervideorenderer/flush().md) — Instructs the receiver to discard pending enqueued sample buffers. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](avsamplebuffervideorenderer/requestmediadatawhenready(on_using_)~1bfb4e.md) — Instructs the target to invoke a client-supplied block repeatedly, at its convenience, in order to gather sample buffers for playback. *(deprecated)*
- [`stopRequestingMediaData()`](avsamplebuffervideorenderer/stoprequestingmediadata().md) — Cancels any current requestMediaDataWhenReadyOnQueue:usingBlock: call. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`AVQueuedSampleBufferRendering`](avqueuedsamplebufferrendering.md) — Methods you can implement to enqueue sample buffers for presentation. *(deprecated)*
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Presentation

- [`AVQueuedSampleBufferRendering`](avqueuedsamplebufferrendering.md) — Methods you can implement to enqueue sample buffers for presentation. *(deprecated)*
- [`AVSampleBufferRenderSynchronizer`](avsamplebufferrendersynchronizer.md) — An object used to synchronize multiple queued sample buffers to a single timeline.
- [`AVSampleBufferDisplayLayer`](avsamplebufferdisplaylayer.md) — An object that displays compressed or uncompressed video frames.
- [`AVSampleBufferAudioRenderer`](avsamplebufferaudiorenderer.md) — An object used to decompress audio and play compressed or uncompressed audio.
