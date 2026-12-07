---
title: "CGPDFStreamCopyData(_:_:)"
path: /documentation/coregraphics/cgpdfstreamcopydata(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfstreamcopydata(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFStreamCopyData(_:_:)

*Function*

Returns the data associated with a PDF stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFStreamCopyData(_ stream: CGPDFStreamRef, _ format: UnsafeMutablePointer<CGPDFDataFormat>) -> CFData?
```

## Parameters

- `stream`: A PDF stream.
- `format`: On return, contains a constant that specifies the format of the data returned—[`CGPDFDataFormat.raw`](cgpdfdataformat/raw.md), [`CGPDFDataFormat.jpegEncoded`](cgpdfdataformat/jpegencoded.md), or [`CGPDFDataFormat.JPEG2000`](cgpdfdataformat/jpeg2000.md).

## Return Value

A CFData object that contains a copy of the stream data. You are responsible for releasing this object.

## See Also

### Getting Data from a PDF Stream

- [`CGPDFStreamGetDictionary(_:)`](cgpdfstreamgetdictionary(__)~645397.md) — Returns the dictionary associated with a PDF stream.
