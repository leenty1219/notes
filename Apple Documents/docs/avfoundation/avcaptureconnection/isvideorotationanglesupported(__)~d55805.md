---
title: "isVideoRotationAngleSupported(_:)"
path: /documentation/avfoundation/avcaptureconnection/isvideorotationanglesupported(_:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/isvideorotationanglesupported(_:)
kind: method
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# isVideoRotationAngleSupported(_:)

*Instance Method*

Returns a Boolean value that indicates whether the connection supports a rotation angle.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
func isVideoRotationAngleSupported(_ videoRotationAngle: CGFloat) -> Bool
```

## Parameters

- `videoRotationAngle`: A rotation angle in degrees.

## See Also

### Rotating a video

- [`videoRotationAngle`](videorotationangle.md) — A rotation angle the connection applies to the video flowing through it.
