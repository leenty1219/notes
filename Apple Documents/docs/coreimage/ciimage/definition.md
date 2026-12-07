---
title: "definition"
path: /documentation/coreimage/ciimage/definition
url: https://developer.apple.com/documentation/coreimage/ciimage/definition
kind: property
module: Core Image
platforms: "macOS 10.4+"
---

# definition

*Instance Property*

Returns a filter shape object that represents the domain of definition of the image.

**Availability:** macOS 10.4+

```swift
var definition: CIFilterShape { get }
```

## Return Value

A filter shape object.

## See Also

### Getting Image Information

- [`extent`](extent.md) — A rectangle that specifies the extent of the image.
- [`properties`](properties.md) — Returns the metadata properties dictionary of the image.
- [`url`](url.md) — The URL from which the image was loaded.
- [`colorSpace`](colorspace.md) — The color space of the image.
- [`orientationTransform(forExifOrientation:)`](orientationtransform(forexiforientation_)~508ca6.md) — Returns the transformation needed to reorient the image to the specified orientation.
