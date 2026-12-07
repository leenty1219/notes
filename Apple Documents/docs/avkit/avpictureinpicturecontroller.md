---
title: "AVPictureInPictureController"
path: /documentation/avkit/avpictureinpicturecontroller
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller
kind: class
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# AVPictureInPictureController

*Class*

A controller that responds to user-initiated Picture in Picture playback of video in a floating, resizable window.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
class AVPictureInPictureController
```

## Mentioned in

- [Adopting Picture in Picture in a custom player](adopting-picture-in-picture-in-a-custom-player.md)
- [Adopting Picture in Picture for video calls](adopting-picture-in-picture-for-video-calls.md)

## Overview

To use Picture in Picture, you need to configure your app to support background audio playback. See [Configuring your app for media playback](../avfoundation/configuring-your-app-for-media-playback.md) for more details.

Before presenting a user interface to start Picture in Picture, call the [`isPictureInPictureSupported()`](avpictureinpicturecontroller/ispictureinpicturesupported().md) method to determine if the current device supports the feature, and check the [`isPictureInPicturePossible`](avpictureinpicturecontroller/ispictureinpicturepossible.md) property value to determine whether PiP is possible in the current context.

> **Important**
>
>  The framework doesn’t support subclassing [`AVPictureInPictureController`](avpictureinpicturecontroller.md).

## Topics

### Creating a controller

- [`init(contentSource:)`](avpictureinpicturecontroller/init(contentsource_)~cfb0e2.md) — Creates a Picture in Picture controller with a content source.
- [`init(playerLayer:)`](avpictureinpicturecontroller/init(playerlayer_)~e3df40.md) — Creates a Picture in Picture controller with a player layer.

### Configuring the content source

- [`contentSource`](avpictureinpicturecontroller/contentsource-swift.property.md) — The source of the controller’s content.
- [`AVPictureInPictureController.ContentSource`](avpictureinpicturecontroller/contentsource-swift.class.md) — An object that represents the source of the content to present in Picture in Picture.

### Accessing the player layer

- [`playerLayer`](avpictureinpicturecontroller/playerlayer.md) — The layer that displays the video content.

### Configuring playback behavior

- [`requiresLinearPlayback`](avpictureinpicturecontroller/requireslinearplayback.md) — A Boolean value that determines whether the controller allows the user to skip media content.

### Accessing the delegate object

- [`delegate`](avpictureinpicturecontroller/delegate.md) — A delegate object for a Picture in Picture controller.
- [`AVPictureInPictureControllerDelegate`](avpictureinpicturecontrollerdelegate.md) — A protocol to adopt to respond to Picture in Picture events.

### Accessing Picture in Picture state

- [`isPictureInPictureSupported()`](avpictureinpicturecontroller/ispictureinpicturesupported().md) — Returns a Boolean value that indicates whether the current device supports Picture in Picture.
- [`isPictureInPicturePossible`](avpictureinpicturecontroller/ispictureinpicturepossible.md) — A Boolean value that indicates whether Picture in Picture playback is currently possible.
- [`isPictureInPictureActive`](avpictureinpicturecontroller/ispictureinpictureactive.md) — A Boolean value that indicates whether the Picture in Picture window is onscreen.
- [`isPictureInPictureSuspended`](avpictureinpicturecontroller/ispictureinpicturesuspended.md) — A Boolean value that indicates whether the system suspends the controller’s Picture in Picture window.

### Controlling Picture in Picture playback

- [`canStopPictureInPicture`](avpictureinpicturecontroller/canstoppictureinpicture.md) — A Boolean value that indicates whether Picture in Picture is active and is able to stop.
- [`canStartPictureInPictureAutomaticallyFromInline`](avpictureinpicturecontroller/canstartpictureinpictureautomaticallyfrominline.md) — A Boolean value that indicates whether Picture in Picture starts automatically when the controller embeds its content inline and the app transitions to the background.
- [`startPictureInPicture()`](avpictureinpicturecontroller/startpictureinpicture().md) — Starts Picture in Picture, if possible.
- [`stopPictureInPicture()`](avpictureinpicturecontroller/stoppictureinpicture().md) — Stops Picture in Picture, if active.
- [`invalidatePlaybackState()`](avpictureinpicturecontroller/invalidateplaybackstate().md) — Invalidates the controller’s current playback state and fetches the updated state from the sample buffer playback delegate object.

### Retrieving Picture in Picture template images

- [`pictureInPictureButtonStartImage`](avpictureinpicturecontroller/pictureinpicturebuttonstartimage.md) — A system-default template image for the button that starts Picture in Picture in your app.
- [`pictureInPictureButtonStopImage`](avpictureinpicturecontroller/pictureinpicturebuttonstopimage.md) — A system-default template image for the button that stops Picture in Picture in your app.
- [`pictureInPictureButtonStartImage(compatibleWith:)`](avpictureinpicturecontroller/pictureinpicturebuttonstartimage(compatiblewith_)~80af9e.md) — Returns a system-default template image that’s compatible with a trait collection for the button that starts Picture in Picture in your app.
- [`pictureInPictureButtonStopImage(compatibleWith:)`](avpictureinpicturecontroller/pictureinpicturebuttonstopimage(compatiblewith_)~a6b4a9.md) — Returns a system-default template image that’s compatible with a trait collection for the button that stops Picture in Picture in your app.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Picture in Picture

- [Adopting Picture in Picture in a standard player](adopting-picture-in-picture-in-a-standard-player.md) — Add Picture in Picture (PiP) playback to your app using a player view controller.
- [Adopting Picture in Picture in a custom player](adopting-picture-in-picture-in-a-custom-player.md) — Add controls to your custom player user interface to invoke Picture in Picture (PiP) playback.
- [Adopting Picture in Picture for video calls](adopting-picture-in-picture-for-video-calls.md) — Add multitasking capability to your video-call apps by using Picture in Picture (PiP).
- [Adopting Picture in Picture playback in tvOS](adopting-picture-in-picture-playback-in-tvos.md) — Add advanced multitasking capabilities to your video apps by using Picture in Picture playback in tvOS.
- [`AVPictureInPictureControllerDelegate`](avpictureinpicturecontrollerdelegate.md) — A protocol to adopt to respond to Picture in Picture events.
- [`AVPictureInPictureSampleBufferPlaybackDelegate`](avpictureinpicturesamplebufferplaybackdelegate.md) — A protocol for controlling playback from a sample buffer display layer in Picture in Picture.
- [`AVPictureInPictureVideoCallViewController`](avpictureinpicturevideocallviewcontroller.md) — A view controller that presents content from a video call in Picture in Picture.
- [`AVPlayerViewPictureInPictureDelegate`](avplayerviewpictureinpicturedelegate.md) — A protocol that defines the methods to implement to respond to Picture in Picture playback events.
