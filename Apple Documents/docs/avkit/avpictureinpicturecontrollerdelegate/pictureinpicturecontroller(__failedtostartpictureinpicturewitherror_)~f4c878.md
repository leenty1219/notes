---
title: "pictureInPictureController(_:failedToStartPictureInPictureWithError:)"
path: /documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontroller(_:failedtostartpictureinpicturewitherror:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontrollerdelegate/pictureinpicturecontroller(_:failedtostartpictureinpicturewitherror:)
kind: method
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# pictureInPictureController(_:failedToStartPictureInPictureWithError:)

*Instance Method*

Tells the delegate that Picture in Picture failed to start.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
optional func pictureInPictureController(_ pictureInPictureController: AVPictureInPictureController, failedToStartPictureInPictureWithError error: any Error)
```

## Parameters

- `pictureInPictureController`: The delegating controller.
- `error`: An error that describes the details of the failure.

## See Also

### Responding to Picture in Picture life cycle events

- [`pictureInPictureControllerWillStartPictureInPicture(_:)`](pictureinpicturecontrollerwillstartpictureinpicture(__)~ad6402.md) — Tells the delegate that Picture in Picture is about to start.
- [`pictureInPictureControllerDidStartPictureInPicture(_:)`](pictureinpicturecontrollerdidstartpictureinpicture(__)~2bccb9.md) — Tells the delegate that Picture in Picture started.
- [`pictureInPictureControllerWillStopPictureInPicture(_:)`](pictureinpicturecontrollerwillstoppictureinpicture(__)~7414cd.md) — Tells the delegate that Picture in Picture is about to stop.
- [`pictureInPictureControllerDidStopPictureInPicture(_:)`](pictureinpicturecontrollerdidstoppictureinpicture(__)~d1c56f.md) — Tells the delegate that Picture in Picture stopped.
