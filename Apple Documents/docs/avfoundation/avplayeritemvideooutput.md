---
title: "AVPlayerItemVideoOutput"
path: /documentation/avfoundation/avplayeritemvideooutput
url: https://developer.apple.com/documentation/avfoundation/avplayeritemvideooutput
kind: class
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+"
---

# AVPlayerItemVideoOutput

*Class*

An object that outputs video frames from a player item.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+

```swift
class AVPlayerItemVideoOutput
```

## Topics

### Creating a video output

- [`init(pixelBufferAttributes:)`](avplayeritemvideooutput/init(pixelbufferattributes_)-7n7v8~4829f5.md) — Creates a video output object using the specified pixel buffer attributes. *(deprecated)*
- [`init(pixelBufferAttributes:)`](avplayeritemvideooutput/init(pixelbufferattributes_)-18izh~db4d12.md) — Initializes an instance of AVPlayerItemVideoOutput, using the specified pixel buffer attributes, for video image output
- [`init(outputSettings:)`](avplayeritemvideooutput/init(outputsettings_)~3c85a9.md) — Creates a video output object initialized with the specified output settings.

### Configuring the delegate

- [`setDelegate(_:queue:)`](avplayeritemvideooutput/setdelegate(__queue_)~ff6015.md) — Sets the delegate and dispatch queue for the receiver.
- [`delegate`](avplayeritemvideooutput/delegate.md) — The delegate for the video output object.
- [`AVPlayerItemOutputPullDelegate`](avplayeritemoutputpulldelegate.md) — Methods you can implement to respond to pixel buffer changes.
- [`delegateQueue`](avplayeritemvideooutput/delegatequeue.md) — The dispatch queue on which to call delegate methods.

### Notifying the delegate of changes

- [`requestNotificationOfMediaDataChange(withAdvanceInterval:)`](avplayeritemvideooutput/requestnotificationofmediadatachange(withadvanceinterval_)~24d2b0.md) — Tells the receiver that the video out put client is entering a quiescent state.

### Getting pixel buffer data

- [`hasNewPixelBuffer(forItemTime:)`](avplayeritemvideooutput/hasnewpixelbuffer(foritemtime_)~7bd85f.md) — Returns a Boolean value that indicates whether video output is available for the specified item time.
- [`copyPixelBuffer(forItemTime:itemTimeForDisplay:)`](avplayeritemvideooutput/copypixelbuffer(foritemtime_itemtimefordisplay_)~c282a6.md) — Retrieves an image that is appropriate for display at the specified item time, and marks the image as acquired. *(deprecated)*
- [`pixelBufferAndDisplayTime(forItemTime:)`](avplayeritemvideooutput/pixelbufferanddisplaytime(foritemtime_)~ae1217.md) — Retrieves an image that is appropriate for display at the specified item time, and marks the image as acquired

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
- [`AVPlayerItemLegibleOutput`](avplayeritemlegibleoutput.md) — An object that vends attributed strings for media with a legible characteristic.
- [`AVPlayerItemRenderedLegibleOutput`](avplayeritemrenderedlegibleoutput.md) — A player item output that vends media with a legible characteristic as rendered pixel buffers.
- [`AVRenderedCaptionImage`](avrenderedcaptionimage.md) — An object that provides a rendered pixel buffer and its position in pixels.
- [`AVPlayerItemMetadataOutput`](avplayeritemmetadataoutput.md) — An object that vends collections of metadata items that a player item’s tracks carry.
- [`AVPlayerItemOutputPushDelegate`](avplayeritemoutputpushdelegate.md) — A protocol that defines the methods to implement to respond to changes in the media data sequence.
- [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) — [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md) delivers `CMSampleBuffers` for [`AVPlayerItem`](avplayeritem.md) playback.
- [`AVPlayerItemSampleBufferOutputConfiguration`](avplayeritemsamplebufferoutputconfiguration.md) — Configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
- [`AVPlayerItemSampleBufferOutputAudioConfiguration`](avplayeritemsamplebufferoutputaudioconfiguration.md) — Audio-specific configuration options specified when creating an [`AVPlayerItemSampleBufferOutput`](avplayeritemsamplebufferoutput.md).
