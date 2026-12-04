---
title: "inputDevicePose3D"
path: /documentation/swiftui/draggesture/value/inputdevicepose3d
url: https://developer.apple.com/documentation/swiftui/draggesture/value/inputdevicepose3d
kind: property
module: SwiftUI
platforms: "visionOS 1.0+"
---

# inputDevicePose3D

*Instance Property*

The 3D pose of the device driving the drag, if one exists.

**Availability:** visionOS 1.0+

```swift
var inputDevicePose3D: Pose3D? { get }
```

## See Also

### Getting 3D position

- [`startLocation3D`](startlocation3d.md) — The 3D start location of the drag gesture.
- [`location3D`](location3d.md) — The 3D location of the drag gesture.
- [`predictedEndLocation3D`](predictedendlocation3d.md) — A prediction of where the final location would be if dragging stopped now, based on the current drag velocity.
- [`translation3D`](translation3d.md) — The translation of the drag gesture from `startLocation3D` to `location3D`.
- [`predictedEndTranslation3D`](predictedendtranslation3d.md) — A prediction of what the final translation would be if dragging stopped now, based on the current drag velocity.
- [`startInputDevicePose3D`](startinputdevicepose3d.md) — The starting 3D pose of the device driving the drag, if one exists.
