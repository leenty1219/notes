---
title: "pictureInPictureControllerWillStopPictureInPicture(_:)"
path: /documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerwillstoppictureinpicture(_:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerwillstoppictureinpicture(_:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# pictureInPictureControllerWillStopPictureInPicture(_:)

*Instance Method*

Tells the delegate that Picture in Picture is about to stop.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
optional func pictureInPictureControllerWillStopPictureInPicture(_ pictureInPictureController: AVPictureInPictureController)
```

## Parameters

- `pictureInPictureController`: The delegating controller.

## See Also

### Responding to Picture in Picture life cycle events

- [`pictureInPictureControllerWillStartPictureInPicture(_:)`](pictureinpicturecontrollerwillstartpictureinpicture(__)~ad6402.md) — Tells the delegate that Picture in Picture is about to start.
- [`pictureInPictureControllerDidStartPictureInPicture(_:)`](pictureinpicturecontrollerdidstartpictureinpicture(__)~2bccb9.md) — Tells the delegate that Picture in Picture started.
- [`pictureInPictureController(_:failedToStartPictureInPictureWithError:)`](pictureinpicturecontroller(__failedtostartpictureinpicturewitherror_)~f4c878.md) — Tells the delegate that Picture in Picture failed to start.
- [`pictureInPictureControllerDidStopPictureInPicture(_:)`](pictureinpicturecontrollerdidstoppictureinpicture(__)~d1c56f.md) — Tells the delegate that Picture in Picture stopped.
