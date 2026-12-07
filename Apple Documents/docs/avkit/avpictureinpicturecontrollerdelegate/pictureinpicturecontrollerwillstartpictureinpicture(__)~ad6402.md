---
title: "pictureInPictureControllerWillStartPictureInPicture(_:)"
path: /documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerwillstartpictureinpicture(_:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerwillstartpictureinpicture(_:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# pictureInPictureControllerWillStartPictureInPicture(_:)

*Instance Method*

Tells the delegate that Picture in Picture is about to start.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
optional func pictureInPictureControllerWillStartPictureInPicture(_ pictureInPictureController: AVPictureInPictureController)
```

## Parameters

- `pictureInPictureController`: The delegating controller.

## Mentioned in

- [Adopting Picture in Picture in a custom player](../adopting-picture-in-picture-in-a-custom-player.md)

## See Also

### Responding to Picture in Picture life cycle events

- [`pictureInPictureControllerDidStartPictureInPicture(_:)`](pictureinpicturecontrollerdidstartpictureinpicture(__)~2bccb9.md) — Tells the delegate that Picture in Picture started.
- [`pictureInPictureController(_:failedToStartPictureInPictureWithError:)`](pictureinpicturecontroller(__failedtostartpictureinpicturewitherror_)~f4c878.md) — Tells the delegate that Picture in Picture failed to start.
- [`pictureInPictureControllerWillStopPictureInPicture(_:)`](pictureinpicturecontrollerwillstoppictureinpicture(__)~7414cd.md) — Tells the delegate that Picture in Picture is about to stop.
- [`pictureInPictureControllerDidStopPictureInPicture(_:)`](pictureinpicturecontrollerdidstoppictureinpicture(__)~d1c56f.md) — Tells the delegate that Picture in Picture stopped.
