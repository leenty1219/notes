---
title: "page(at:)"
path: /documentation/coregraphics/cgpdfdocument/page(at:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument/page(at:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# page(at:)

*Instance Method*

Returns a page from a Core Graphics PDF document.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func page(at pageNumber: Int) -> CGPDFPage?
```

## Parameters

- `pageNumber`: The number of the page requested.

## Return Value

Return the PDF page corresponding to the specified page number, or `NULL` if no such page exists in the document. Pages are numbered starting at 1.

## See Also

### Examining a PDF Document

- [`catalog`](catalog.md) — Returns the document catalog of a Core Graphics PDF document.
- [`fileIdentifier`](fileidentifier.md) — Gets the file identifier for a PDF document.
- [`info`](info.md) — Gets the information dictionary for a PDF document.
- [`numberOfPages`](numberofpages.md) — Returns the number of pages in a PDF document.
- [`getVersion(majorVersion:minorVersion:)`](getversion(majorversion_minorversion_)~c5d9a3.md) — Returns the major and minor version numbers of a Core Graphics PDF document.
