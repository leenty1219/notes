---
title: "colorSpace"
path: /documentation/coreimage/cicolor/colorspace
url: https://developer.apple.com/documentation/coreimage/cicolor/colorspace
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# colorSpace

*Instance Property*

Returns the `CGColorSpace` associated with the color

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var colorSpace: CGColorSpace { get }
```

## See Also

### Getting Color Components

- [`components`](components.md) — Return a pointer to an array of `CGFloat` values including alpha.
- [`numberOfComponents`](numberofcomponents.md) — Returns the color components of the color including alpha.
- [`red`](red-swift.property.md) — Returns the unpremultiplied red component of the color.
- [`green`](green-swift.property.md) — Returns the unpremultiplied green component of the color.
- [`blue`](blue-swift.property.md) — Returns the unpremultiplied blue component of the color.
- [`alpha`](alpha.md) — Returns the alpha value of the color.
- [`stringRepresentation`](stringrepresentation.md) — Returns a formatted string with the unpremultiplied color and alpha components of the color.
