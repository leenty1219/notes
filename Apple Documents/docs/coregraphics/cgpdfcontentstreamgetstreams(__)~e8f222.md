---
title: "CGPDFContentStreamGetStreams(_:)"
path: /documentation/coregraphics/cgpdfcontentstreamgetstreams(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfcontentstreamgetstreams(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFContentStreamGetStreams(_:)

*Function*

Gets the array of PDF content streams contained in a PDF content stream object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFContentStreamGetStreams(_ cs: CGPDFContentStreamRef) -> CFArray?
```

## Parameters

- `cs`: A PDF content stream object.

## Return Value

The array of PDF content streams that make up the content stream object represented by the `cs` parameter.

## See Also

### Getting Data from a PDF Content Stream Object

- [`CGPDFContentStreamGetResource(_:_:_:)`](cgpdfcontentstreamgetresource(______)~a1957f.md) — Gets the specified resource from a PDF content stream object.
