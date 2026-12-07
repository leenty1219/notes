---
title: "CGPDFContentStreamRelease(_:)"
path: /documentation/coregraphics/cgpdfcontentstreamrelease(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfcontentstreamrelease(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFContentStreamRelease(_:)

*Function*

Decrements the retain count of a PDF content stream object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFContentStreamRelease(_ cs: CGPDFContentStreamRef)
```

## Parameters

- `cs`: A PDF content stream.

## See Also

### Retaining and Releasing a PDF Content Stream Object

- [`CGPDFContentStreamRetain(_:)`](cgpdfcontentstreamretain(__)~9f20df.md) — Increments the retain count of a PDF content stream object.
