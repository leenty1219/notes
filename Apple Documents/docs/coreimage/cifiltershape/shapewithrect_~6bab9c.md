---
title: "shapeWithRect:"
path: /documentation/coreimage/cifiltershape/shapewithrect:
url: https://developer.apple.com/documentation/coreimage/cifiltershape/shapewithrect:
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# shapeWithRect:

*Type Method*

Creates a filter shape object and initializes it with a rectangle.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) shapeWithRect:(CGRect) r;
```

## Parameters

- `r`: A rectangle. The filter shape object will contain the smallest integral rectangle specified by this argument.

## See Also

### Related Documentation

- [`init(rect:)`](init(rect_)~faab18.md) — Initializes a filter shape object with a rectangle.
- [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185)
