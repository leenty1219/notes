---
title: "AVPlayerItemSampleBufferOutput"
path: /documentation/avfoundation/avplayeritemsamplebufferoutput
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsamplebufferoutput
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVPlayerItemSampleBufferOutput

*Class*

[`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) delivers `CMSampleBuffers` for [`AVPlayerItem`](avplayeritem.md) playback.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
class AVPlayerItemSampleBufferOutput
```

## Overview

Playback only happens when the [`AVPlayerItem`](avplayeritem.md) is the current item of its [`AVPlayer`](avplayer.md).

Create an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) with a [`AVPlayerItemSampleBufferOutputAudioConfiguration`](avplayeritemsamplebufferoutputaudioconfiguration.md) to configure it to deliver `CMSampleBuffers` containing the decoded audio, and attach it to the [`AVPlayerItem`](avplayeritem.md) using `-[AVPlayerItem addOutput:]`; the audio will be in the format specified by the configuration object’s `requestedAudioFormat`.

Note that [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) may be used to pull `CMSampleBuffers` far ahead of the current play time.  Practical use requires clients to monitor the item timebase time, and pause pulling when they have received CMSampleBuffers sufficient to prepare for near-term-future playback or processing.

Marker-only `CMSampleBuffers` may be among those returned; you can detect and skip these by testing whether `CMSampleBufferGetNumSamples(sampleBuffer) == 0`.

The output `CMSampleBuffers` will have appropriate OutputPresentationTimeStamps for playback, but beyond that, synchronizing presentation to the AVPlayerItem’s timebase is entirely up to the client.

Currently supported for HLS `AVPlayerItems` only, and only for delivering decoded PCM audio.

## Topics

### Creating a sample buffer output

- [`init(configuration:)`](avplayeritemsamplebufferoutput/init(configuration_)~7890ba.md) — Initializes an instance of [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).

### Retrieving sample buffers

- [`nextAvailableSampleBuffer()`](avplayeritemsamplebufferoutput/nextavailablesamplebuffer().md) — Returns the next sample buffer if it is already available.
- [`nextSampleBuffer()`](avplayeritemsamplebufferoutput/nextsamplebuffer().md) — Returns next sample buffer once it becomes available.
- [`AVPlayerItemSampleBufferOutput.SampleBufferInSequence`](avplayeritemsamplebufferoutput/samplebufferinsequence.md) — Holds the information necessary for processing generated sample buffers.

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
- [`AVPlayerItemMetadataOutput`](avplayeritemmetadataoutput.md) — An object that vends collections of metadata items that a player item’s tracks carry.
- [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) — A protocol that defines the methods to implement to respond to changes in the media data sequence.
- [`AVPlayerItemSampleBufferOutputConfiguration`](avplayeritemsamplebufferoutputconfiguration.md) — Configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
- [`AVPlayerItemSampleBufferOutputAudioConfiguration`](avplayeritemsamplebufferoutputaudioconfiguration.md) — Audio-specific configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
