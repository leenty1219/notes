---
title: "session"
path: /documentation/avkit/avcaptureview/session
url: https://developer.apple.com/documentation/avkit/avcaptureview/session
kind: property
module: AVKit
platforms: "macOS 10.10+"
---

# session

*Instance Property*

The view’s associated capture session.

**Availability:** macOS 10.10+

```swift
var session: AVCaptureSession? { get }
```

## Discussion

This property’s default value is a capture session configured for movie file recordings of audio and video data. Use the [`setSession(_:showVideoPreview:showAudioPreview:)`](setsession(__showvideopreview_showaudiopreview_)~2d0935.md) method to provide a custom capture session. Modifying the capture session changes its visual representation in the view.

## See Also

### Configuring the capture session

- [`setSession(_:showVideoPreview:showAudioPreview:)`](setsession(__showvideopreview_showaudiopreview_)~2d0935.md) — Sets the view’s capture session.
