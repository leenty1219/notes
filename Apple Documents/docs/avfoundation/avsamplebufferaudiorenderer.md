---
title: "AVSampleBufferAudioRenderer"
path: /documentation/avfoundation/avsamplebufferaudiorenderer
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer
kind: class
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# AVSampleBufferAudioRenderer

*Class*

An object used to decompress audio and play compressed or uncompressed audio.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class AVSampleBufferAudioRenderer
```

## Mentioned in

- [Implementing flexible enhanced buffering for your content](implementing-flexible-enhanced-buffering-for-your-content.md)
- [Supporting AirPlay in your app](supporting-airplay-in-your-app.md)

## Overview

You must add an instance of this class to an [`AVSampleBufferRenderSynchronizer`](avsamplebufferrendersynchronizer.md) before queuing the first sample buffer.

## Topics

### Determining rendering status

- [`status`](avsamplebufferaudiorenderer/status.md) — The status of the audio renderer. *(deprecated)*
- [`AVQueuedSampleBufferRenderingStatus`](avqueuedsamplebufferrenderingstatus.md) — The statuses for sample buffer rendering. *(deprecated)*

### Removing queued buffers

- [`flush(fromSourceTime:completionHandler:)`](avsamplebufferaudiorenderer/flush(fromsourcetime_completionhandler_)~3cc400.md) — Flushes queued sample buffers with presentation time stamps later than or equal to the specified time. *(deprecated)*
- [`AVSampleBufferAudioRendererFlushTimeKey`](avsamplebufferaudiorendererflushtimekey.md) — The key that indicates the presentation timestamp of the first queued sample that was flushed. *(deprecated)*

### Configuring time and pitch

- [`audioTimePitchAlgorithm`](avsamplebufferaudiorenderer/audiotimepitchalgorithm.md) — The processing algorithm used to manage audio pitch at different rates.
- [`AVAudioTimePitchAlgorithm`](avaudiotimepitchalgorithm.md) — An algorithm used to set the audio pitch as the rate changes.

### Configuring audio spatialization

- [`allowedAudioSpatializationFormats`](avsamplebufferaudiorenderer/allowedaudiospatializationformats.md) — The source audio channel layouts the audio renderer supports for spatialization.

### Managing audio output

- [`volume`](avsamplebufferaudiorenderer/volume.md) — The current audio volume for the audio renderer.
- [`isMuted`](avsamplebufferaudiorenderer/ismuted.md) — A Boolean value that indicates whether audio for the renderer is in a muted state.
- [`audioOutputDeviceUniqueID`](avsamplebufferaudiorenderer/audiooutputdeviceuniqueid.md) — The unique identifier of the output device used to play audio.

### Responding to errors

- [`error`](avsamplebufferaudiorenderer/error.md) — The error that caused the renderer to no longer render sample buffers. *(deprecated)*

### Classes

- [`AVSampleBufferAudioRenderer.Receiver`](avsamplebufferaudiorenderer/receiver.md)

### Instance Properties

- [`hasSufficientMediaDataForReliablePlaybackStart`](avsamplebufferaudiorenderer/hassufficientmediadataforreliableplaybackstart.md) — Indicates whether the enqueued media data meets the renderer’s preroll level. *(deprecated)*
- [`isReadyForMoreMediaData`](avsamplebufferaudiorenderer/isreadyformoremediadata.md) — Indicates the readiness of the receiver to accept more sample buffers. *(deprecated)*

### Instance Methods

- [`enqueue(_:)`](avsamplebufferaudiorenderer/enqueue(__)~79b204.md) — Sends a sample buffer in order to render its contents. *(deprecated)*
- [`flush()`](avsamplebufferaudiorenderer/flush().md) — Instructs the receiver to discard pending enqueued sample buffers. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](avsamplebufferaudiorenderer/requestmediadatawhenready(on_using_)~1bfb4e.md) — Instructs the target to invoke a client-supplied block repeatedly, at its convenience, in order to gather sample buffers for playback. *(deprecated)*
- [`stopRequestingMediaData()`](avsamplebufferaudiorenderer/stoprequestingmediadata().md) — Cancels any current requestMediaDataWhenReadyOnQueue:usingBlock: call. *(deprecated)*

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
- [`AVSampleBufferVideoRenderer`](avsamplebuffervideorenderer.md) — An object that enqueues video sample buffers for rendering.
