---
title: "AVPlayerItemOutputPushDelegate"
path: /documentation/avfoundation/avplayeritemoutputpushdelegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemoutputpushdelegate
kind: protocol
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayerItemOutputPushDelegate

*Protocol*

A protocol that defines the methods to implement to respond to changes in the media data sequence.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVPlayerItemOutputPushDelegate : NSObjectProtocol, Sendable
```

## Topics

### Flushing sequence state

- [`outputSequenceWasFlushed(_:)`](avplayeritemoutputpushdelegate/outputsequencewasflushed(__)~f52873.md) — Tells the delegate that the output is starting a new sequence of media data.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`AVPlayerItemLegibleOutputPushDelegate`](avplayeritemlegibleoutputpushdelegate.md) — Methods you can implement to provide alternative attributed-string output.
- [`AVPlayerItemMetadataOutputPushDelegate`](avplayeritemmetadataoutputpushdelegate.md) — Methods you can implement to provide additional metadata.
- [`AVPlayerItemRenderedLegibleOutputPushDelegate`](avplayeritemrenderedlegibleoutputpushdelegate.md) — A delegate that handles the rendered pixel buffers produced by a rendered legible output object.

## See Also

### Media output

- [`AVPlayerVideoOutput`](avplayervideooutput.md) — An object that receives video data from a player object.
- [`AVVideoOutputSpecification`](avvideooutputspecification.md) — An object that specifies the pixel buffer attributes and tag collections handled by a player video output.
- [`AVPlayerItemOutput`](avplayeritemoutput.md) — An abstract class that defines the common interface to output media data from a player item.
- [`AVPlayerItemVideoOutput`](avplayeritemvideooutput.md) — An object that outputs video frames from a player item.
- [`AVPlayerItemLegibleOutput`](avplayeritemlegibleoutput.md) — An object that vends attributed strings for media with a legible characteristic.
- [`AVPlayerItemRenderedLegibleOutput`](avplayeritemrenderedlegibleoutput.md) — A player item output that vends media with a legible characteristic as rendered pixel buffers.
- [`AVRenderedCaptionImage`](avrenderedcaptionimage.md) — An object that provides a rendered pixel buffer and its position in pixels.
- [`AVPlayerItemMetadataOutput`](avplayeritemmetadataoutput.md) — An object that vends collections of metadata items that a player item’s tracks carry.
- [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) — [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) delivers `CMSampleBuffers` for [`AVPlayerItem`](avplayeritem.md) playback.
- [`AVPlayerItemSampleBufferOutputConfiguration`](avplayeritemsamplebufferoutputconfiguration.md) — Configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
- [`AVPlayerItemSampleBufferOutputAudioConfiguration`](avplayeritemsamplebufferoutputaudioconfiguration.md) — Audio-specific configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
