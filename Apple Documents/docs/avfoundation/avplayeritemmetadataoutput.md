---
title: "AVPlayerItemMetadataOutput"
path: /documentation/avfoundation/avplayeritemmetadataoutput
url: https://developer.apple.com/documentation/avfoundation/avplayeritemmetadataoutput
kind: class
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVPlayerItemMetadataOutput

*Class*

An object that vends collections of metadata items that a player item’s tracks carry.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVPlayerItemMetadataOutput
```

## Overview

> **Note**
>
>  Setting the value of [`suppressesPlayerRendering`](avplayeritemoutput/suppressesplayerrendering.md) on an instance of `AVPlayerItemMetadataOutput` has no effect.

## Topics

### Creating a metadata output

- [`init(identifiers:)`](avplayeritemmetadataoutput/init(identifiers_)~3d95e0.md) — Creates an instance of AVPlayerItemMetadataOutput.

### Configuring the delegate

- [`advanceIntervalForDelegateInvocation`](avplayeritemmetadataoutput/advanceintervalfordelegateinvocation.md) — The time interval, in seconds, the player item metadata output object messages its delegate earlier than normal.
- [`delegate`](avplayeritemmetadataoutput/delegate.md) — The delegate object.
- [`AVPlayerItemMetadataOutputPushDelegate`](avplayeritemmetadataoutputpushdelegate.md) — Methods you can implement to provide additional metadata.
- [`delegateQueue`](avplayeritemmetadataoutput/delegatequeue.md) — The dispatch queue on which messages are sent to the delegate.
- [`setDelegate(_:queue:)`](avplayeritemmetadataoutput/setdelegate(__queue_)~ff6015.md) — Sets the delegate and a dispatch queue on which the delegate is called.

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
- [`AVPlayerItemRenderedLegibleOutput`](avplayeritemrenderedlegibleoutput.md) — A player item output that vends media with a legible characteristic as rendered pixel buffers.
- [`AVRenderedCaptionImage`](avrenderedcaptionimage.md) — An object that provides a rendered pixel buffer and its position in pixels.
- [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) — A protocol that defines the methods to implement to respond to changes in the media data sequence.
- [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) — [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) delivers `CMSampleBuffers` for [`AVPlayerItem`](avplayeritem.md) playback.
- [`AVPlayerItemSampleBufferOutputConfiguration`](avplayeritemsamplebufferoutputconfiguration.md) — Configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
- [`AVPlayerItemSampleBufferOutputAudioConfiguration`](avplayeritemsamplebufferoutputaudioconfiguration.md) — Audio-specific configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
