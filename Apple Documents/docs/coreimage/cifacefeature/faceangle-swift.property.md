---
title: "faceAngle"
path: /documentation/coreimage/cifacefeature/faceangle-swift.property
url: https://developer.apple.com/documentation/coreimage/cifacefeature/faceangle-swift.property
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+"
---

# faceAngle

*Instance Property*

The rotation of the face.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+

```swift
var faceAngle: Float { get }
```

## Discussion

Rotation is measured counterclockwise in degrees, with zero indicating that a line drawn between the eyes is horizontal relative to the image orientation.

## See Also

### Locating Faces

- [`bounds`](bounds-swift.property.md) — A rectangle indicating the position and extent of the face feature in image coordinates.
- [`hasFaceAngle`](hasfaceangle-swift.property.md) — A Boolean value that indicates whether information about face rotation is available.
