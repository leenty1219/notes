---
title: "pictureInPictureControllerDidStopPictureInPicture(_:)"
path: /documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerdidstoppictureinpicture(_:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerdidstoppictureinpicture(_:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# pictureInPictureControllerDidStopPictureInPicture(_:)

*Instance Method*

Tells the delegate that Picture in Picture stopped.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
optional func pictureInPictureControllerDidStopPictureInPicture(_ pictureInPictureController: AVPictureInPictureController)
```

## Parameters

- `pictureInPictureController`: The delegating controller.

## Mentioned in

- [Adopting Picture in Picture in a custom player](../adopting-picture-in-picture-in-a-custom-player.md)

## See Also

### Responding to Picture in Picture life cycle events

- [`pictureInPictureControllerWillStartPictureInPicture(_:)`](pictureinpicturecontrollerwillstartpictureinpicture(__)~ad6402.md) — Tells the delegate that Picture in Picture is about to start.
- [`pictureInPictureControllerDidStartPictureInPicture(_:)`](pictureinpicturecontrollerdidstartpictureinpicture(__)~2bccb9.md) — Tells the delegate that Picture in Picture started.
- [`pictureInPictureController(_:failedToStartPictureInPictureWithError:)`](pictureinpicturecontroller(__failedtostartpictureinpicturewitherror_)~f4c878.md) — Tells the delegate that Picture in Picture failed to start.
- [`pictureInPictureControllerWillStopPictureInPicture(_:)`](pictureinpicturecontrollerwillstoppictureinpicture(__)~7414cd.md) — Tells the delegate that Picture in Picture is about to stop.
