---
title: "info"
path: /documentation/coregraphics/cgpdfdocument/info
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument/info
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# info

*Instance Property*

Gets the information dictionary for a PDF document.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var info: CGPDFDictionaryRef? { get }
```

## See Also

### Examining a PDF Document

- [`catalog`](catalog.md) — Returns the document catalog of a Core Graphics PDF document.
- [`fileIdentifier`](fileidentifier.md) — Gets the file identifier for a PDF document.
- [`numberOfPages`](numberofpages.md) — Returns the number of pages in a PDF document.
- [`getVersion(majorVersion:minorVersion:)`](getversion(majorversion_minorversion_)~c5d9a3.md) — Returns the major and minor version numbers of a Core Graphics PDF document.
- [`page(at:)`](page(at_)~e9b950.md) — Returns a page from a Core Graphics PDF document.
