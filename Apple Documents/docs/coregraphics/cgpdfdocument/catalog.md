---
title: "catalog"
path: /documentation/coregraphics/cgpdfdocument/catalog
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument/catalog
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# catalog

*Instance Property*

Returns the document catalog of a Core Graphics PDF document.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var catalog: CGPDFDictionaryRef? { get }
```

## Discussion

The entries in a PDF document catalog recursively describe the contents of the PDF document. You can access the contents of a PDF document catalog by calling the function [`catalog`](catalog.md). For information on accessing PDF metadata, see [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066).

## See Also

### Examining a PDF Document

- [`fileIdentifier`](fileidentifier.md) — Gets the file identifier for a PDF document.
- [`info`](info.md) — Gets the information dictionary for a PDF document.
- [`numberOfPages`](numberofpages.md) — Returns the number of pages in a PDF document.
- [`getVersion(majorVersion:minorVersion:)`](getversion(majorversion_minorversion_)~c5d9a3.md) — Returns the major and minor version numbers of a Core Graphics PDF document.
- [`page(at:)`](page(at_)~e9b950.md) — Returns a page from a Core Graphics PDF document.
