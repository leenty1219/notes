---
title: "CGPDFContentStreamCreateWithPage(_:)"
path: /documentation/coregraphics/cgpdfcontentstreamcreatewithpage(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfcontentstreamcreatewithpage(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFContentStreamCreateWithPage(_:)

*Function*

Creates a content stream object from a PDF page object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFContentStreamCreateWithPage(_ page: CGPDFPage) -> CGPDFContentStreamRef
```

## Parameters

- `page`: A PDF page object.

## Return Value

A new [`CGPDFContentStreamRef`](cgpdfcontentstreamref.md) object. In Objective-C, you’re responsible for releasing this object by calling the [`CGPDFContentStreamRelease(_:)`](cgpdfcontentstreamrelease(__)~837dbc.md) function.

## Discussion

A [`CGPDFContentStreamRef`](cgpdfcontentstreamref.md) object can contain more than one PDF content stream. To retrieve an array of the PDF content streams in the object, call the function [`CGPDFContentStreamGetStreams(_:)`](cgpdfcontentstreamgetstreams(__)~e8f222.md). To obtain the resources associated with a [`CGPDFContentStreamRef`](cgpdfcontentstreamref.md) object, call the function [`CGPDFContentStreamGetResource(_:_:_:)`](cgpdfcontentstreamgetresource(______)~a1957f.md).

## See Also

### Creating a PDF Content Stream Object

- [`CGPDFContentStreamCreateWithStream(_:_:_:)`](cgpdfcontentstreamcreatewithstream(______)~679e7d.md) — Creates a PDF content stream object from an existing PDF content stream object.
