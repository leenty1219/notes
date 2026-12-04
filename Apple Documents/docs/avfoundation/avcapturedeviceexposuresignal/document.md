---
title: "document"
path: /documentation/avfoundation/avcapturedeviceexposuresignal/document
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceexposuresignal/document
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+"
---

# document

*Type Property*

When enabled, auto exposure may close the aperture to improve sharpness of textual scenes.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, tvOS 27.0+

```swift
static let document: AVCaptureDeviceExposureSignal
```

## See Also

### Exposure signals

- [`flicker`](flicker.md) — When enabled, auto exposure may adjust the aperture to help exposure duration avoid synchronization with artificial lighting frequencies.
- [`groupPhoto`](groupphoto.md) — When enabled, auto exposure may close the aperture to increase depth of field when multiple faces are in the scene.
- [`starburst`](starburst.md) — When enabled, auto exposure may open the aperture to remove diffraction artifacts from point light sources.
- [`subjectMotion`](subjectmotion.md) — When enabled, auto exposure may close the aperture or decrease the exposure duration to reduce motion blur when there is a lot of motion in the scene.
