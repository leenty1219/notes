---
title: "CGPDFString"
path: /documentation/coregraphics/cgpdfstring
url: https://developer.apple.com/documentation/coregraphics/cgpdfstring
kind: collectionGroup
module: Core Graphics
---

# CGPDFString

*API Collection*

A text string in a PDF document.

## Overview

A PDF string object is a series of bytes—unsigned integer values in the range 0 to 255.

The string elements are not integer objects, but are stored in a more compact format. For more information on the representation of strings in PDF, see the latest version of *PDF Reference*, Adobe Systems Incorporated.

This object is not derived from CFType and therefore there are no functions for retaining and releasing it. CGPDFString objects exist as constituent parts of a CGPDFDocument object, and are managed by their container.

## Topics

### Converting PDF Strings

- [`CGPDFStringCopyTextString(_:)`](cgpdfstringcopytextstring(__)~2072f2.md) — Returns a CFString object that represents a PDF string as a text string.
- [`CGPDFStringCopyDate(_:)`](cgpdfstringcopydate(__)~09658b.md) — Converts a string to a date.

### Getting PDF String Data

- [`CGPDFStringGetBytePtr(_:)`](cgpdfstringgetbyteptr(__)~a505d7.md) — Returns a pointer to the bytes of a PDF string.
- [`CGPDFStringGetLength(_:)`](cgpdfstringgetlength(__)~6a56ed.md) — Returns the number of bytes in a PDF string.

### Data Types

- [`CGPDFStringRef`](cgpdfstringref.md) — A data type that represents a string in a PDF document.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)
