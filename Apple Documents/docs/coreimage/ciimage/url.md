---
title: "url"
path: /documentation/coreimage/ciimage/url
url: https://developer.apple.com/documentation/coreimage/ciimage/url
kind: property
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# url

*Instance Property*

The URL from which the image was loaded.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
var url: URL? { get }
```

## Discussion

A URL is available only if the image object was created with a URL (such as with the [`init(contentsOf:)`](init(contentsof_)~d53f41.md) method or related methods). Otherwise, this property’s value is `nil`.

## See Also

### Getting Image Information

- [`definition`](definition.md) — Returns a filter shape object that represents the domain of definition of the image.
- [`extent`](extent.md) — A rectangle that specifies the extent of the image.
- [`properties`](properties.md) — Returns the metadata properties dictionary of the image.
- [`colorSpace`](colorspace.md) — The color space of the image.
- [`orientationTransform(forExifOrientation:)`](orientationtransform(forexiforientation_)~508ca6.md) — Returns the transformation needed to reorient the image to the specified orientation.
