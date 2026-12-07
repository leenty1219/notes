---
title: "AVSampleBufferDisplayLayer"
path: /documentation/avfoundation/avsamplebufferdisplaylayer
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer
kind: class
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 10.2+, visionOS 1.0+"
---

# AVSampleBufferDisplayLayer

*Class*

An object that displays compressed or uncompressed video frames.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 10.2+, visionOS 1.0+

```swift
@MainActor class AVSampleBufferDisplayLayer
```

## Topics

### Accessing the video renderer

- [`sampleBufferRenderer`](avsamplebufferdisplaylayer/samplebufferrenderer.md) — An object that enqueues video sample buffers for rendering.

### Configuring the layer

- [`isReadyForDisplay`](avsamplebufferdisplaylayer/isreadyfordisplay.md) — A Boolean value that indicates whether the first video frame is ready for display.
- [`controlTimebase`](avsamplebufferdisplaylayer/controltimebase.md) — A timebase that determines how the layer interprets timestamps.
- [`videoGravity`](avsamplebufferdisplaylayer/videogravity.md) — A value that indicates how the layer displays video within its bounds.
- [`AVLayerVideoGravity`](avlayervideogravity.md) — A structure that defines how a layer displays a player’s visual content within the layer’s bounds.

### Protecting content

- [`preventsCapture`](avsamplebufferdisplaylayer/preventscapture.md) — A Boolean value that indicates whether the layer protects against screen capture.
- [`isOutputObscuredDueToInsufficientExternalProtection`](avsamplebufferdisplaylayer/isoutputobscuredduetoinsufficientexternalprotection.md) — A Boolean value that indicates whether the system obscures decoded output due to insufficient external protection on the current device.

### Preventing backgrounding

- [`preventsDisplaySleepDuringVideoPlayback`](avsamplebufferdisplaylayer/preventsdisplaysleepduringvideoplayback.md) — A Boolean value that indicates whether the layer prevents the system from sleeping during video playback.
- [`preventsAutomaticBackgroundingDuringVideoPlayback`](avsamplebufferdisplaylayer/preventsautomaticbackgroundingduringvideoplayback.md) — A Boolean value that indicates whether video playback prevents the system from automatically backgrounding an app.

### Handling errors

- [`AVSampleBufferDisplayLayerFailedToDecode`](../foundation/nsnotification/name-swift.struct/avsamplebufferdisplaylayerfailedtodecode.md) — A notification the system posts when a sample buffer display layer fails to decode.
- [`AVSampleBufferDisplayLayerFailedToDecodeNotificationErrorKey`](avsamplebufferdisplaylayerfailedtodecodenotificationerrorkey.md) — The key for the corresponding error.

### Deprecated

- [Deprecated symbols](avsamplebufferdisplaylayer-deprecated-symbols.md) — Review unsupported symbols and their replacements.

## Relationships

### Inherits From

- [`CALayer`](../quartzcore/calayer.md) — An object that manages image-based content and allows you to perform animations on that content.

### Conforms To

- [`AVQueuedSampleBufferRendering`](avqueuedsamplebufferrendering.md) — Methods you can implement to enqueue sample buffers for presentation. *(deprecated)*
- [`CAMediaTiming`](../quartzcore/camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Presentation

- [`AVQueuedSampleBufferRendering`](avqueuedsamplebufferrendering.md) — Methods you can implement to enqueue sample buffers for presentation. *(deprecated)*
- [`AVSampleBufferRenderSynchronizer`](avsamplebufferrendersynchronizer.md) — An object used to synchronize multiple queued sample buffers to a single timeline.
- [`AVSampleBufferVideoRenderer`](avsamplebuffervideorenderer.md) — An object that enqueues video sample buffers for rendering.
- [`AVSampleBufferAudioRenderer`](avsamplebufferaudiorenderer.md) — An object used to decompress audio and play compressed or uncompressed audio.
