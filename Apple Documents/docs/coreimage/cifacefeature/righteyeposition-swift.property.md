---
title: "rightEyePosition"
path: /documentation/coreimage/cifacefeature/righteyeposition-swift.property
url: https://developer.apple.com/documentation/coreimage/cifacefeature/righteyeposition-swift.property
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+"
---

# rightEyePosition

*Instance Property*

The image coordinate of the center of the right eye.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+

```swift
var rightEyePosition: CGPoint { get }
```

## Discussion

> **Note**
>
> The right eye is on the right side of the face from the observer’s perspective. It is not the right eye from the subject’s perspective.

## See Also

### Identifying Facial Features

- [`hasLeftEyePosition`](haslefteyeposition-swift.property.md) — A Boolean value that indicates whether the detector found the face’s left eye.
- [`hasRightEyePosition`](hasrighteyeposition-swift.property.md) — A Boolean value that indicates whether the detector found the face’s right eye.
- [`hasMouthPosition`](hasmouthposition-swift.property.md) — A Boolean value that indicates whether the detector found the face’s mouth.
- [`leftEyePosition`](lefteyeposition-swift.property.md) — The image coordinate of the center of the left eye.
- [`mouthPosition`](mouthposition-swift.property.md) — The image coordinate of the center of the mouth.
- [`hasSmile`](hassmile-swift.property.md) — A Boolean value that indicates whether a smile is detected in the face.
- [`leftEyeClosed`](lefteyeclosed-swift.property.md) — A Boolean value that indicates whether a closed left eye is detected in the face.
- [`rightEyeClosed`](righteyeclosed-swift.property.md) — A Boolean value that indicates whether a closed right eye is detected in the face.
