---
title: "AVPlayerItemRenderedLegibleOutput"
path: /documentation/avfoundation/avplayeritemrenderedlegibleoutput
url: https://developer.apple.com/documentation/avfoundation/avplayeritemrenderedlegibleoutput
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# AVPlayerItemRenderedLegibleOutput

*Class*

A player item output that vends media with a legible characteristic as rendered pixel buffers.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
class AVPlayerItemRenderedLegibleOutput
```

## Topics

### Creating an output

- [`init(videoDisplay:)`](avplayeritemrenderedlegibleoutput/init(videodisplay_)~180382.md) — Creates a rendered legible output object.

### Configuring an output

- [`advanceIntervalForDelegateInvocation`](avplayeritemrenderedlegibleoutput/advanceintervalfordelegateinvocation.md) — Permits advance invocation of the associated delegate, if any.
- [`videoDisplaySize`](avplayeritemrenderedlegibleoutput/videodisplaysize.md) — Set the video display size to use for rendering of pixel buffers.

### Setting a delegate

- [`delegate`](avplayeritemrenderedlegibleoutput/delegate.md) — A delegate object for this output.
- [`setDelegate(_:queue:)`](avplayeritemrenderedlegibleoutput/setdelegate(__queue_)~ff6015.md) — Sets the delegate object and the queue on which it’s invoked.
- [`delegateQueue`](avplayeritemrenderedlegibleoutput/delegatequeue.md) — The dispatch queue on which the output calls the delegate object.
- [`AVPlayerItemRenderedLegibleOutputPushDelegate`](avplayeritemrenderedlegibleoutputpushdelegate.md) — A delegate that handles the rendered pixel buffers produced by a rendered legible output object.

### Initializers

- [`init(videoDisplaySize:)`](avplayeritemrenderedlegibleoutput/init(videodisplaysize_)~06f9af.md)

## Relationships

### Inherits From

- [`AVPlayerItemOutput`](avplayeritemoutput.md) — An abstract class that defines the common interface to output media data from a player item.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Media output

- [`AVPlayerVideoOutput`](avplayervideooutput.md) — An object that receives video data from a player object.
- [`AVVideoOutputSpecification`](avvideooutputspecification.md) — An object that specifies the pixel buffer attributes and tag collections handled by a player video output.
- [`AVPlayerItemOutput`](avplayeritemoutput.md) — An abstract class that defines the common interface to output media data from a player item.
- [`AVPlayerItemVideoOutput`](avplayeritemvideooutput.md) — An object that outputs video frames from a player item.
- [`AVPlayerItemLegibleOutput`](avplayeritemlegibleoutput.md) — An object that vends attributed strings for media with a legible characteristic.
- [`AVRenderedCaptionImage`](avrenderedcaptionimage.md) — An object that provides a rendered pixel buffer and its position in pixels.
- [`AVPlayerItemMetadataOutput`](avplayeritemmetadataoutput.md) — An object that vends collections of metadata items that a player item’s tracks carry.
- [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) — A protocol that defines the methods to implement to respond to changes in the media data sequence.
- [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) — [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) delivers `CMSampleBuffers` for [`AVPlayerItem`](avplayeritem.md) playback.
- [`AVPlayerItemSampleBufferOutputConfiguration`](avplayeritemsamplebufferoutputconfiguration.md) — Configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
- [`AVPlayerItemSampleBufferOutputAudioConfiguration`](avplayeritemsamplebufferoutputaudioconfiguration.md) — Audio-specific configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
