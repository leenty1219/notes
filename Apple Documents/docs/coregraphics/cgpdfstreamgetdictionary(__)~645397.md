---
title: "CGPDFStreamGetDictionary(_:)"
path: /documentation/coregraphics/cgpdfstreamgetdictionary(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfstreamgetdictionary(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFStreamGetDictionary(_:)

*Function*

Returns the dictionary associated with a PDF stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFStreamGetDictionary(_ stream: CGPDFStreamRef) -> CGPDFDictionaryRef?
```

## Parameters

- `stream`: A PDF stream.

## Return Value

The PDF dictionary for the specified stream.

## See Also

### Getting Data from a PDF Stream

- [`CGPDFStreamCopyData(_:_:)`](cgpdfstreamcopydata(____)~b100d9.md) — Returns the data associated with a PDF stream.
