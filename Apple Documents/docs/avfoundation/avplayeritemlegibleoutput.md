---
title: "AVPlayerItemLegibleOutput"
path: /documentation/avfoundation/avplayeritemlegibleoutput
url: https://developer.apple.com/documentation/avfoundation/avplayeritemlegibleoutput
kind: class
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# AVPlayerItemLegibleOutput

*Class*

An object that vends attributed strings for media with a legible characteristic.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class AVPlayerItemLegibleOutput
```

## Topics

### Creating a legible output

- [`init(mediaSubtypesForNativeRepresentation:)`](avplayeritemlegibleoutput/init(mediasubtypesfornativerepresentation_)~caa8a7.md) — Creates an initialized legible-output object.

### Configuring text styling

- [`textStylingResolution`](avplayeritemlegibleoutput/textstylingresolution-swift.property.md) — A string identifier indicating the degree of text styling to be applied to attributed strings vended by the  object.
- [`AVPlayerItemLegibleOutput.TextStylingResolution`](avplayeritemlegibleoutput/textstylingresolution-swift.struct.md) — A text styling resolution.

### Configuring the delegate

- [`delegate`](avplayeritemlegibleoutput/delegate.md) — The delegate of the output class.
- [`setDelegate(_:queue:)`](avplayeritemlegibleoutput/setdelegate(__queue_)~ff6015.md) — Sets the receiver’s delegate and a dispatch queue on which the delegate is called.
- [`AVPlayerItemLegibleOutputPushDelegate`](avplayeritemlegibleoutputpushdelegate.md) — Methods you can implement to provide alternative attributed-string output.
- [`advanceIntervalForDelegateInvocation`](avplayeritemlegibleoutput/advanceintervalfordelegateinvocation.md) — The time interval, in seconds, that a player item legible output object messages its delegate earlier than normal.
- [`delegateQueue`](avplayeritemlegibleoutput/delegatequeue.md) — The dispatch queue on which the delegate is called.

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
- [`AVPlayerItemRenderedLegibleOutput`](avplayeritemrenderedlegibleoutput.md) — A player item output that vends media with a legible characteristic as rendered pixel buffers.
- [`AVRenderedCaptionImage`](avrenderedcaptionimage.md) — An object that provides a rendered pixel buffer and its position in pixels.
- [`AVPlayerItemMetadataOutput`](avplayeritemmetadataoutput.md) — An object that vends collections of metadata items that a player item’s tracks carry.
- [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) — A protocol that defines the methods to implement to respond to changes in the media data sequence.
- [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) — [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) delivers `CMSampleBuffers` for [`AVPlayerItem`](avplayeritem.md) playback.
- [`AVPlayerItemSampleBufferOutputConfiguration`](avplayeritemsamplebufferoutputconfiguration.md) — Configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
- [`AVPlayerItemSampleBufferOutputAudioConfiguration`](avplayeritemsamplebufferoutputaudioconfiguration.md) — Audio-specific configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
