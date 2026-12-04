---
title: "CGPDFContentStreamGetResource(_:_:_:)"
path: /documentation/coregraphics/cgpdfcontentstreamgetresource(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfcontentstreamgetresource(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFContentStreamGetResource(_:_:_:)

*Function*

Gets the specified resource from a PDF content stream object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFContentStreamGetResource(_ cs: CGPDFContentStreamRef, _ category: UnsafePointer<CChar>, _ name: UnsafePointer<CChar>) -> CGPDFObjectRef?
```

## Parameters

- `cs`: A PDF content stream object.
- `category`: A string that specifies the category of the resource you want to obtain.
- `name`: A string that specifies the name of the resource you want to obtain.

## Return Value

The resource dictionary.

## Discussion

You can use this function to obtain resources used by the content stream, such as forms, patterns, color spaces, and fonts.

## See Also

### Getting Data from a PDF Content Stream Object

- [`CGPDFContentStreamGetStreams(_:)`](cgpdfcontentstreamgetstreams(__)~e8f222.md) — Gets the array of PDF content streams contained in a PDF content stream object.
