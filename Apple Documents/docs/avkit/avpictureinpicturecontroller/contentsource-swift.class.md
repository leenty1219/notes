---
title: "AVPictureInPictureController.ContentSource"
path: /documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class
kind: class
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# AVPictureInPictureController.ContentSource

*Class*

An object that represents the source of the content to present in Picture in Picture.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class ContentSource
```

## Mentioned in

- [Adopting Picture in Picture for video calls](../adopting-picture-in-picture-for-video-calls.md)

## Overview

The system supports displaying content from an [`AVPlayerLayer`](../../avfoundation/avplayerlayer.md) or [`AVSampleBufferDisplayLayer`](../../avfoundation/avsamplebufferdisplaylayer.md) in a Picture in Picture window. Use an instance of this class to describe the source of your app’s content.

## Topics

### Creating a content source

- [`init(playerLayer:)`](contentsource-swift.class/init(playerlayer_)~e3df40.md) — Creates a content source with a player layer.
- [`init(sampleBufferDisplayLayer:playbackDelegate:)`](contentsource-swift.class/init(samplebufferdisplaylayer_playbackdelegate_)~d2e482.md) — Creates a content source with a sample buffer display layer.
- [`init(activeVideoCallSourceView:contentViewController:)`](contentsource-swift.class/init(activevideocallsourceview_contentviewcontroller_)~8f99cf.md) — Creates a content source with an active video call.

### Accessing the presentation layer

- [`playerLayer`](contentsource-swift.class/playerlayer.md) — The presenting player layer.
- [`sampleBufferDisplayLayer`](contentsource-swift.class/samplebufferdisplaylayer.md) — The presenting sample buffer display layer.

### Accessing the active call presentation

- [`activeVideoCallSourceView`](contentsource-swift.class/activevideocallsourceview.md) — The view that contains the video content of the call.
- [`activeVideoCallContentViewController`](contentsource-swift.class/activevideocallcontentviewcontroller.md) — The view controller that presents the video call content.
- [`AVPictureInPictureVideoCallViewController`](../avpictureinpicturevideocallviewcontroller.md) — A view controller that presents content from a video call in Picture in Picture.

### Configuring the delegate

- [`sampleBufferPlaybackDelegate`](contentsource-swift.class/samplebufferplaybackdelegate.md) — A delegate object that responds to sample buffer playback events.
- [`AVPictureInPictureSampleBufferPlaybackDelegate`](../avpictureinpicturesamplebufferplaybackdelegate.md) — A protocol for controlling playback from a sample buffer display layer in Picture in Picture.

### Invalidating state

- [`invalidatePlaybackState()`](invalidateplaybackstate().md) — Invalidates the controller’s current playback state and fetches the updated state from the sample buffer playback delegate object.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Configuring the content source

- [`contentSource`](contentsource-swift.property.md) — The source of the controller’s content.
