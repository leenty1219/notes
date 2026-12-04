---
title: "CGPDFBox.bleedBox"
path: /documentation/coregraphics/cgpdfbox/bleedbox
url: https://developer.apple.com/documentation/coregraphics/cgpdfbox/bleedbox
kind: case
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPDFBox.bleedBox

*Case*

The page bleed box—a rectangle, expressed in default user space units, that defines the region to which the contents of the page should be clipped when output in a production environment.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case bleedBox
```

## See Also

### Constants

- [`CGPDFBox.mediaBox`](mediabox.md) — The page media box—a rectangle, expressed in default user space units, that defines the boundaries of the physical medium on which the page is intended to be displayed or printed
- [`CGPDFBox.cropBox`](cropbox.md) — The page crop box—a rectangle, expressed in default user space units, that defines the visible region of default user space. When the page is displayed or printed, its contents are to be clipped to this rectangle.
- [`CGPDFBox.trimBox`](trimbox.md) — The page trim box—a rectangle, expressed in default user space units, that defines the intended dimensions of the finished page after trimming.
- [`CGPDFBox.artBox`](artbox.md) — The page art box—a rectangle, expressed in default user space units, defining the extent of the page’s meaningful content (including potential white space) as intended by the page’s creator.
