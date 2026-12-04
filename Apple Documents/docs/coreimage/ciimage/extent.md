---
title: "extent"
path: /documentation/coreimage/ciimage/extent
url: https://developer.apple.com/documentation/coreimage/ciimage/extent
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# extent

*Instance Property*

A rectangle that specifies the extent of the image.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var extent: CGRect { get }
```

## Mentioned in

- [Selectively Focusing on an Image](../selectively-focusing-on-an-image.md)

## Discussion

This rectangle specifies the extent of the image in working space coordinates.

## See Also

### Getting Image Information

- [`definition`](definition.md) — Returns a filter shape object that represents the domain of definition of the image.
- [`properties`](properties.md) — Returns the metadata properties dictionary of the image.
- [`url`](url.md) — The URL from which the image was loaded.
- [`colorSpace`](colorspace.md) — The color space of the image.
- [`orientationTransform(forExifOrientation:)`](orientationtransform(forexiforientation_)~508ca6.md) — Returns the transformation needed to reorient the image to the specified orientation.
