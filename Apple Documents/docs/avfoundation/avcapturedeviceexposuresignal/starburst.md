---
title: "starburst"
path: /documentation/avfoundation/avcapturedeviceexposuresignal/starburst
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceexposuresignal/starburst
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+"
---

# starburst

*Type Property*

When enabled, auto exposure may open the aperture to remove diffraction artifacts from point light sources.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+

```swift
static let starburst: AVCaptureDeviceExposureSignal
```

## See Also

### Exposure signals

- [`document`](document.md) — When enabled, auto exposure may close the aperture to improve sharpness of textual scenes.
- [`flicker`](flicker.md) — When enabled, auto exposure may adjust the aperture to help exposure duration avoid synchronization with artificial lighting frequencies.
- [`groupPhoto`](groupphoto.md) — When enabled, auto exposure may close the aperture to increase depth of field when multiple faces are in the scene.
- [`subjectMotion`](subjectmotion.md) — When enabled, auto exposure may close the aperture or decrease the exposure duration to reduce motion blur when there is a lot of motion in the scene.
