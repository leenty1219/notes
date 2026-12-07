---
title: "pictureInPictureControllerDidStartPictureInPicture(_:)"
path: /documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerdidstartpictureinpicture(_:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontrollerdidstartpictureinpicture(_:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# pictureInPictureControllerDidStartPictureInPicture(_:)

*Instance Method*

Tells the delegate that Picture in Picture started.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
optional func pictureInPictureControllerDidStartPictureInPicture(_ pictureInPictureController: AVPictureInPictureController)
```

## Parameters

- `pictureInPictureController`: The delegating controller.

## See Also

### Responding to Picture in Picture life cycle events

- [`pictureInPictureControllerWillStartPictureInPicture(_:)`](pictureinpicturecontrollerwillstartpictureinpicture(__)~ad6402.md) — Tells the delegate that Picture in Picture is about to start.
- [`pictureInPictureController(_:failedToStartPictureInPictureWithError:)`](pictureinpicturecontroller(__failedtostartpictureinpicturewitherror_)~f4c878.md) — Tells the delegate that Picture in Picture failed to start.
- [`pictureInPictureControllerWillStopPictureInPicture(_:)`](pictureinpicturecontrollerwillstoppictureinpicture(__)~7414cd.md) — Tells the delegate that Picture in Picture is about to stop.
- [`pictureInPictureControllerDidStopPictureInPicture(_:)`](pictureinpicturecontrollerdidstoppictureinpicture(__)~d1c56f.md) — Tells the delegate that Picture in Picture stopped.
