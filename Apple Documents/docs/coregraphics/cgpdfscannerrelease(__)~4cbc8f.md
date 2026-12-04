---
title: "CGPDFScannerRelease(_:)"
path: /documentation/coregraphics/cgpdfscannerrelease(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfscannerrelease(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFScannerRelease(_:)

*Function*

Decrements the retain count of a scanner object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFScannerRelease(_ scanner: CGPDFScannerRef)
```

## Parameters

- `scanner`: The scanner object to release.

## See Also

### Retaining and Releasing PDF Scanner Objects

- [`CGPDFScannerRetain(_:)`](cgpdfscannerretain(__)~0bf6a6.md) — Increments the retain count of a scanner object.
