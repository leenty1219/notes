---
title: "pageNumber"
path: /documentation/coregraphics/cgpdfpage/pagenumber
url: https://developer.apple.com/documentation/coregraphics/cgpdfpage/pagenumber
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# pageNumber

*Instance Property*

Returns the page number of the specified PDF page.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var pageNumber: Int { get }
```

## See Also

### Getting Page Information

- [`getBoxRect(_:)`](getboxrect(__)~34ff93.md) — Returns the rectangle that represents a type of box for a content region or page dimensions of a PDF page.
- [`dictionary`](dictionary.md) — Returns the dictionary of a PDF page.
- [`document`](document.md) — Returns the document for a page.
- [`rotationAngle`](rotationangle.md) — Returns the rotation angle of a PDF page, in degrees.
- [`getDrawingTransform(_:rect:rotate:preserveAspectRatio:)`](getdrawingtransform(__rect_rotate_preserveaspectratio_)~cc7120.md) — Returns the affine transform that maps a box to a given rectangle on a PDF page.
