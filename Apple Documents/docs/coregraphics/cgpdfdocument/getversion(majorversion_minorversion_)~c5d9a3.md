---
title: "getVersion(majorVersion:minorVersion:)"
path: /documentation/coregraphics/cgpdfdocument/getversion(majorversion:minorversion:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfdocument/getversion(majorversion:minorversion:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# getVersion(majorVersion:minorVersion:)

*Instance Method*

Returns the major and minor version numbers of a Core Graphics PDF document.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func getVersion(majorVersion: UnsafeMutablePointer<Int32>, minorVersion: UnsafeMutablePointer<Int32>)
```

## Parameters

- `majorVersion`: On return, contains the major version number of the document.
- `minorVersion`: On return, contains the minor version number of the document.

## Discussion

On return, the values of the `majorVersion` and `minorVersion` parameters are set to the major and minor version numbers of the document respectively.

## See Also

### Examining a PDF Document

- [`catalog`](catalog.md) — Returns the document catalog of a Core Graphics PDF document.
- [`fileIdentifier`](fileidentifier.md) — Gets the file identifier for a PDF document.
- [`info`](info.md) — Gets the information dictionary for a PDF document.
- [`numberOfPages`](numberofpages.md) — Returns the number of pages in a PDF document.
- [`page(at:)`](page(at_)~e9b950.md) — Returns a page from a Core Graphics PDF document.
