---
title: "CGPDFPage"
path: /documentation/coregraphics/cgpdfpage
url: https://developer.apple.com/documentation/coregraphics/cgpdfpage
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPDFPage

*Class*

A type that represents a page in a PDF document.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGPDFPage
```

## Topics

### Getting Page Information

- [`getBoxRect(_:)`](cgpdfpage/getboxrect(__)~34ff93.md) — Returns the rectangle that represents a type of box for a content region or page dimensions of a PDF page.
- [`dictionary`](cgpdfpage/dictionary.md) — Returns the dictionary of a PDF page.
- [`document`](cgpdfpage/document.md) — Returns the document for a page.
- [`pageNumber`](cgpdfpage/pagenumber.md) — Returns the page number of the specified PDF page.
- [`rotationAngle`](cgpdfpage/rotationangle.md) — Returns the rotation angle of a PDF page, in degrees.
- [`getDrawingTransform(_:rect:rotate:preserveAspectRatio:)`](cgpdfpage/getdrawingtransform(__rect_rotate_preserveaspectratio_)~cc7120.md) — Returns the affine transform that maps a box to a given rectangle on a PDF page.

### Working with Core Foundation Types

- [`typeID`](cgpdfpage/typeid.md) — Returns the CFType ID for PDF page objects.

### Constants

- [`CGPDFBox`](cgpdfbox.md) — Box types for a PDF page.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)
