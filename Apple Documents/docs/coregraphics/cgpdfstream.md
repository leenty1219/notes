---
title: "CGPDFStream"
path: /documentation/coregraphics/cgpdfstream
url: https://developer.apple.com/documentation/coregraphics/cgpdfstream
kind: collectionGroup
module: Core Graphics
---

# CGPDFStream

*API Collection*

A stream or sequence of data bytes in a PDF document.

## Overview

A PDF stream  consists  of a dictionary that describes a sequence of bytes. Streams typically represent objects with potentially large amounts of data, such as images and page descriptions.

This object is not derived from CFType and therefore there are no functions for retaining and releasing it.

## Topics

### Getting Data from a PDF Stream

- [`CGPDFStreamCopyData(_:_:)`](cgpdfstreamcopydata(____)~b100d9.md) — Returns the data associated with a PDF stream.
- [`CGPDFStreamGetDictionary(_:)`](cgpdfstreamgetdictionary(__)~645397.md) — Returns the dictionary associated with a PDF stream.

### Data Types

- [`CGPDFStreamRef`](cgpdfstreamref.md) — A type that represents a PDF stream.

### Constants

- [`CGPDFDataFormat`](cgpdfdataformat.md) — The encoding format of PDF data.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)
