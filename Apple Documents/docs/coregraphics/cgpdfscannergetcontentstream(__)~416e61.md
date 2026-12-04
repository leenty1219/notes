---
title: "CGPDFScannerGetContentStream(_:)"
path: /documentation/coregraphics/cgpdfscannergetcontentstream(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfscannergetcontentstream(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFScannerGetContentStream(_:)

*Function*

Returns the content stream associated with a PDF scanner object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFScannerGetContentStream(_ scanner: CGPDFScannerRef) -> CGPDFContentStreamRef
```

## Parameters

- `scanner`: The scanner object whose content stream you want to obtain.

## Return Value

The content stream associated with `scanner`.

## See Also

### Parsing Content

- [`CGPDFScannerScan(_:)`](cgpdfscannerscan(__)~50db3b.md) — Parses the content stream of a PDF scanner object.
