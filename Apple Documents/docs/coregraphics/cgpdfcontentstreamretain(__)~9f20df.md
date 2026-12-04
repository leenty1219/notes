---
title: "CGPDFContentStreamRetain(_:)"
path: /documentation/coregraphics/cgpdfcontentstreamretain(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfcontentstreamretain(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFContentStreamRetain(_:)

*Function*

Increments the retain count of a PDF content stream object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFContentStreamRetain(_ cs: CGPDFContentStreamRef) -> CGPDFContentStreamRef
```

## Parameters

- `cs`: A PDF content stream object.

## Return Value

The same PDF content stream you passed in as the `cs` parameter.

## See Also

### Retaining and Releasing a PDF Content Stream Object

- [`CGPDFContentStreamRelease(_:)`](cgpdfcontentstreamrelease(__)~837dbc.md) — Decrements the retain count of a PDF content stream object.
