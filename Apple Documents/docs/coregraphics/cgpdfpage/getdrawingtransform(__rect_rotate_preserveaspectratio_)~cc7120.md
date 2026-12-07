---
title: "getDrawingTransform(_:rect:rotate:preserveAspectRatio:)"
path: /documentation/coregraphics/cgpdfpage/getdrawingtransform(_:rect:rotate:preserveaspectratio:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfpage/getdrawingtransform(_:rect:rotate:preserveaspectratio:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# getDrawingTransform(_:rect:rotate:preserveAspectRatio:)

*Instance Method*

Returns the affine transform that maps a box to a given rectangle on a PDF page.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func getDrawingTransform(_ box: CGPDFBox, rect: CGRect, rotate: Int32, preserveAspectRatio: Bool) -> CGAffineTransform
```

## Parameters

- `box`: A constant that specifies the type of box. For possible values, see [`CGPDFBox`](../cgpdfbox.md).
- `rect`: A Quartz rectangle.
- `rotate`: An integer, that must be a multiple of `90`, that specifies the angle by which the specified rectangle is rotated clockwise.
- `preserveAspectRatio`: A Boolean value that specifies whether or not the aspect ratio should be preserved. A value of [`true`](../../swift/true.md) specifies that the aspect ratio should be preserved.

## Return Value

An affine transform that maps the box specified by the `box` parameter to the rectangle specified by the `rect` parameter.

## Discussion

Quartz constructs the affine transform as follows:

- Computes the effective rectangle by intersecting the rectangle associated with `box` and the `/MediaBox` entry of the specified page.
- Rotates the effective rectangle according to the page’s `/Rotate` entry.
- Centers the resulting rectangle on `rect`.If the value of the `rotate` parameter is non-zero, then the rectangle is rotated clockwise by rotate degrees. The value of `rotate` must be a multiple of 90.
- Scales the rectangle, if necessary, so that it coincides with the edges of `rect`. If the value of `preserveAspectRatio` parameter is [`true`](../../swift/true.md), then the final rectangle coincides with the edges of `rect` only in the more restrictive dimension.

## See Also

### Getting Page Information

- [`getBoxRect(_:)`](getboxrect(__)~34ff93.md) — Returns the rectangle that represents a type of box for a content region or page dimensions of a PDF page.
- [`dictionary`](dictionary.md) — Returns the dictionary of a PDF page.
- [`document`](document.md) — Returns the document for a page.
- [`pageNumber`](pagenumber.md) — Returns the page number of the specified PDF page.
- [`rotationAngle`](rotationangle.md) — Returns the rotation angle of a PDF page, in degrees.
