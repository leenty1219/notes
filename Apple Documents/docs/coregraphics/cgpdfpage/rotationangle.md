---
title: "rotationAngle"
path: /documentation/coregraphics/cgpdfpage/rotationangle
url: https://developer.apple.com/documentation/coregraphics/cgpdfpage/rotationangle
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# rotationAngle

*Instance Property*

Returns the rotation angle of a PDF page, in degrees.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var rotationAngle: Int32 { get }
```

## Discussion

The returned value is the value of the `/Rotate` entry in the page’s dictionary.

## See Also

### Getting Page Information

- [`getBoxRect(_:)`](getboxrect(__)~34ff93.md) — Returns the rectangle that represents a type of box for a content region or page dimensions of a PDF page.
- [`dictionary`](dictionary.md) — Returns the dictionary of a PDF page.
- [`document`](document.md) — Returns the document for a page.
- [`pageNumber`](pagenumber.md) — Returns the page number of the specified PDF page.
- [`getDrawingTransform(_:rect:rotate:preserveAspectRatio:)`](getdrawingtransform(__rect_rotate_preserveaspectratio_)~cc7120.md) — Returns the affine transform that maps a box to a given rectangle on a PDF page.
