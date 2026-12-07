---
title: "colorSpace"
path: /documentation/coreimage/ciimage/colorspace
url: https://developer.apple.com/documentation/coreimage/ciimage/colorspace
kind: property
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# colorSpace

*Instance Property*

The color space of the image.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
var colorSpace: CGColorSpace? { get }
```

## Discussion

This property’s value is `nil` if the image’s color space cannot be determined.

## See Also

### Getting Image Information

- [`definition`](definition.md) — Returns a filter shape object that represents the domain of definition of the image.
- [`extent`](extent.md) — A rectangle that specifies the extent of the image.
- [`properties`](properties.md) — Returns the metadata properties dictionary of the image.
- [`url`](url.md) — The URL from which the image was loaded.
- [`orientationTransform(forExifOrientation:)`](orientationtransform(forexiforientation_)~508ca6.md) — Returns the transformation needed to reorient the image to the specified orientation.
