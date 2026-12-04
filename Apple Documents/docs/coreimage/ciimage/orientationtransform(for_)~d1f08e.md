---
title: "orientationTransform(for:)"
path: /documentation/coreimage/ciimage/orientationtransform(for:)
url: https://developer.apple.com/documentation/coreimage/ciimage/orientationtransform(for:)
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# orientationTransform(for:)

*Instance Method*

The affine transform for changing the image to the given orientation.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func orientationTransform(for orientation: CGImagePropertyOrientation) -> CGAffineTransform
```

## Discussion

Returns a [`CGAffineTransform`](../../corefoundation/cgaffinetransform.md) for the [`CGImagePropertyOrientation`](../../imageio/cgimagepropertyorientation.md) value to apply to the image.

## See Also

### Working with Orientation

- [`oriented(_:)`](oriented(__)~7cca5c.md) — Transforms the original image by a given orientation.
