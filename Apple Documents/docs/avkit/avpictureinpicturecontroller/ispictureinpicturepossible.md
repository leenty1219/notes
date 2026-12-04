---
title: "isPictureInPicturePossible"
path: /documentation/avkit/avpictureinpicturecontroller/ispictureinpicturepossible
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/ispictureinpicturepossible
kind: property
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# isPictureInPicturePossible

*Instance Property*

A Boolean value that indicates whether Picture in Picture playback is currently possible.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var isPictureInPicturePossible: Bool { get }
```

## Mentioned in

- [Adopting Picture in Picture in a custom player](../adopting-picture-in-picture-in-a-custom-player.md)

## Discussion

This property value is `false` if another app, like FaceTime, is presenting Picture in Picture content.

This property is key-value observable.

## See Also

### Accessing Picture in Picture state

- [`isPictureInPictureSupported()`](ispictureinpicturesupported().md) — Returns a Boolean value that indicates whether the current device supports Picture in Picture.
- [`isPictureInPictureActive`](ispictureinpictureactive.md) — A Boolean value that indicates whether the Picture in Picture window is onscreen.
- [`isPictureInPictureSuspended`](ispictureinpicturesuspended.md) — A Boolean value that indicates whether the system suspends the controller’s Picture in Picture window.
