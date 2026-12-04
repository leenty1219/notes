---
title: "CGPDFScannerRetain(_:)"
path: /documentation/coregraphics/cgpdfscannerretain(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfscannerretain(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFScannerRetain(_:)

*Function*

Increments the retain count of a scanner object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFScannerRetain(_ scanner: CGPDFScannerRef) -> CGPDFScannerRef
```

## Parameters

- `scanner`: The scanner object to retain.

## Return Value

The same scanner object passed to the function in the `scanner` parameter.

## See Also

### Retaining and Releasing PDF Scanner Objects

- [`CGPDFScannerRelease(_:)`](cgpdfscannerrelease(__)~4cbc8f.md) — Decrements the retain count of a scanner object.
