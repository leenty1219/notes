---
title: "getBoxRect(_:)"
path: /documentation/coregraphics/cgpdfpage/getboxrect(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfpage/getboxrect(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# getBoxRect(_:)

*Instance Method*

Returns the rectangle that represents a type of box for a content region or page dimensions of a PDF page.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func getBoxRect(_ box: CGPDFBox) -> CGRect
```

## Parameters

- `box`: A constant that specifies the type of box. For possible values, see [`CGPDFBox`](../cgpdfbox.md).

## Return Value

Returns the rectangle associated with the type of box specified by the `box` parameter in the specified page.

## Discussion

Returns the rectangle associated with the specified box in the specified page. This is the value of the corresponding entry (such as `/MediaBox`, `/ArtBox`, and so on) in the page’s dictionary.

## See Also

### Getting Page Information

- [`dictionary`](dictionary.md) — Returns the dictionary of a PDF page.
- [`document`](document.md) — Returns the document for a page.
- [`pageNumber`](pagenumber.md) — Returns the page number of the specified PDF page.
- [`rotationAngle`](rotationangle.md) — Returns the rotation angle of a PDF page, in degrees.
- [`getDrawingTransform(_:rect:rotate:preserveAspectRatio:)`](getdrawingtransform(__rect_rotate_preserveaspectratio_)~cc7120.md) — Returns the affine transform that maps a box to a given rectangle on a PDF page.
