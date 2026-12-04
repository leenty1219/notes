---
title: "previewLayer"
path: /documentation/avfoundation/avcapturedevice/rotationcoordinator/previewlayer
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/rotationcoordinator/previewlayer
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# previewLayer

*Instance Property*

The layer that displays a camera preview the coordinator calculates a video rotation angle for.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
weak var previewLayer: CALayer? { get }
```

## Discussion

The coordinator updates its [`videoRotationAngleForHorizonLevelPreview`](videorotationangleforhorizonlevelpreview.md) property by monitoring the layer and the physical rotation of [`device`](device.md).

## See Also

### Inspecting a coordinator’s configuration

- [`device`](device.md) — The capture device the coordinator monitors to track its physical rotation.
