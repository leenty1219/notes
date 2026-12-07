---
title: "AVPlayerLayer"
path: /documentation/avfoundation/avplayerlayer
url: https://developer.apple.com/documentation/avfoundation/avplayerlayer
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# AVPlayerLayer

*Class*

An object that presents the visual contents of a player object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
class AVPlayerLayer
```

## Mentioned in

- [Selecting subtitles and alternative audio tracks](selecting-subtitles-and-alternative-audio-tracks.md)

## Overview

A common way to use this object in iOS or tvOS is as the backing layer for a [`UIView`](../uikit/uiview.md), as the following example shows:

```swift
/// A view that displays the visual contents of a player object.
class PlayerView: UIView {

    // Override the property to make AVPlayerLayer the view's backing layer.
    override static var layerClass: AnyClass { AVPlayerLayer.self }
    
    // The associated player object.
    var player: AVPlayer? {
        get { playerLayer.player }
        set { playerLayer.player = newValue }
    }
    
    private var playerLayer: AVPlayerLayer { layer as! AVPlayerLayer }
}
```

> **Important**
>
>  The value of a player layer’s inherited [`contents`](../quartzcore/calayer/contents.md) property is opaque and you can’t change it.

## Topics

### Creating a player layer

- [`init(player:)`](avplayerlayer/init(player_)~8409ce.md) — Creates a layer object to present the visual contents of a player’s current item.

### Configuring the presentation

- [`videoRect`](avplayerlayer/videorect.md) — The current size and position of the video image that displays within the layer’s bounds.
- [`videoGravity`](avplayerlayer/videogravity.md) — A value that specifies how the layer displays the player’s visual content within the layer’s bounds.
- [`AVLayerVideoGravity`](avlayervideogravity.md) — A structure that defines how a layer displays a player’s visual content within the layer’s bounds.

### Determining display readiness

- [`isReadyForDisplay`](avplayerlayer/isreadyfordisplay.md) — A Boolean value that indicates whether the first video frame of the player’s current item is ready for display.

### Accessing the player

- [`player`](avplayerlayer/player.md) — The player whose visual content the layer displays.

### Processing pixel buffers

- [`pixelBufferAttributes`](avplayerlayer/pixelbufferattributes.md) — The attributes of the visual output that displays in the player layer during playback.
- [`displayedPixelBuffer()`](avplayerlayer/displayedpixelbuffer().md) — Returns the pixel buffer that the player layer currently displays. *(deprecated)*
- [`displayedReadOnlyPixelBuffer()`](avplayerlayer/displayedreadonlypixelbuffer().md) — Returns the pixel buffer which is currently being displayed.

### Instance Methods

- [`setCaptionPreviewProfileID(_:position:text:)`](avplayerlayer/setcaptionpreviewprofileid(__position_text_)~bec71e.md) — Starts displaying a caption preview with the specified accessibility profile.
- [`stopShowingCaptionPreview()`](avplayerlayer/stopshowingcaptionpreview().md) — Stops showing the caption preview.

## Relationships

### Inherits From

- [`CALayer`](../quartzcore/calayer.md) — An object that manages image-based content and allows you to perform animations on that content.

### Conforms To

- [`CAMediaTiming`](../quartzcore/camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Presentation

- [Monitoring playback progress in your app](monitoring-playback-progress-in-your-app.md) — Observe the playback of a media asset to update your app’s user-interface state.
- [Using HEVC video with alpha](using-hevc-video-with-alpha.md) — Play, write, and export HEVC video with an alpha channel to add overlay effects to your video processing.
- [`AVSynchronizedLayer`](avsynchronizedlayer.md) — A Core Animation layer that derives its timing from a player item so that you can synchronize layer animations with media playback.
