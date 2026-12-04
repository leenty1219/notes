---
title: "CGPDFScannerScan(_:)"
path: /documentation/coregraphics/cgpdfscannerscan(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfscannerscan(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFScannerScan(_:)

*Function*

Parses the content stream of a PDF scanner object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFScannerScan(_ scanner: CGPDFScannerRef) -> Bool
```

## Parameters

- `scanner`: The scanner object whose content stream you want to parse.

## Return Value

[`true`](../swift/true.md) if the entire stream is parsed successfully; [`false`](../swift/false.md) if parsing fails (for example, if the stream data is corrupted).

## Discussion

The function [`CGPDFScannerScan(_:)`](cgpdfscannerscan(__)~50db3b.md) parses the PDF content stream associated with the scanner. Each time Core Graphics parses a PDF operator for which you register a callback, Core Graphics invokes your callback.

## See Also

### Parsing Content

- [`CGPDFScannerGetContentStream(_:)`](cgpdfscannergetcontentstream(__)~416e61.md) — Returns the content stream associated with a PDF scanner object.
