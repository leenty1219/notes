---
title: "oriented(_:)"
path: /documentation/coreimage/ciimage/oriented(_:)
url: https://developer.apple.com/documentation/coreimage/ciimage/oriented(_:)
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# oriented(_:)

*Instance Method*

Transforms the original image by a given orientation.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func oriented(_ orientation: CGImagePropertyOrientation) -> CIImage
```

## Discussion

Returns a new image representing the original image transformed for the given [`CGImagePropertyOrientation`](../../imageio/cgimagepropertyorientation.md).

## See Also

### Working with Orientation

- [`orientationTransform(for:)`](orientationtransform(for_)~d1f08e.md) — The affine transform for changing the image to the given orientation.
