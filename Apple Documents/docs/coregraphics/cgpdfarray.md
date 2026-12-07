---
title: "CGPDFArray"
path: /documentation/coregraphics/cgpdfarray
url: https://developer.apple.com/documentation/coregraphics/cgpdfarray
kind: collectionGroup
module: Core Graphics
---

# CGPDFArray

*API Collection*

An array structure within a PDF document.

## Overview

PDF arrays may be heterogeneous—that is, they may contain any other PDF objects, including PDF strings, PDF dictionaries, and other PDF arrays.

Many `CGPDFArray` functions to retrieve values from a PDF array take the form:

```objc
bool CGPDFArrayGet<DataType> (
 CGPDFArrayRef array,
 size_t index,
 <DataType>Ref *value
);
```

These functions test the data type of the object at the specified index. If the object is not of the expected type, the function returns [`false`](../swift/false.md). If the object is of the expected type, the function returns [`true`](../swift/true.md), and the object is passed back in the `value` parameter.

This type is not derived from [`CFTypeRef`](../corefoundation/cftyperef.md) and therefore there are no functions for retaining and releasing it. [`CGPDFArrayRef`](cgpdfarrayref.md) objects exist only as constituent parts of a [`CGPDFDocument`](cgpdfdocument.md) object, and they are managed by their container.

## Topics

### Getting Data from a PDF Array

- [`CGPDFArrayGetArray(_:_:_:)`](cgpdfarraygetarray(______)~1b5ada.md) — Returns whether an object at a given index in a PDF array is another PDF array and, if so, retrieves that array.
- [`CGPDFArrayGetBoolean(_:_:_:)`](cgpdfarraygetboolean(______)~b4cb78.md) — Returns whether an object at a given index in a PDF array is a PDF Boolean and, if so, retrieves that Boolean.
- [`CGPDFArrayGetCount(_:)`](cgpdfarraygetcount(__)~9dbd7e.md) — Returns the number of items in a PDF array.
- [`CGPDFArrayGetDictionary(_:_:_:)`](cgpdfarraygetdictionary(______)~6736d2.md) — Returns whether an object at a given index in a PDF array is a PDF dictionary and, if so, retrieves that dictionary.
- [`CGPDFArrayGetInteger(_:_:_:)`](cgpdfarraygetinteger(______)~fa85a6.md) — Returns whether an object at a given index in a PDF array is a PDF integer and, if so, retrieves that object.
- [`CGPDFArrayGetName(_:_:_:)`](cgpdfarraygetname(______)~8ce0b7.md) — Returns whether an object at a given index in a PDF array is a PDF name reference (represented as a constant C string) and, if so, retrieves that name.
- [`CGPDFArrayGetNull(_:_:)`](cgpdfarraygetnull(____)~9a7070.md) — Returns whether an object at a given index in a Quartz PDF array is a PDF null.
- [`CGPDFArrayGetNumber(_:_:_:)`](cgpdfarraygetnumber(______)~2be159.md) — Returns whether an object at a given index in a PDF array is a PDF number and, if so, retrieves that object.
- [`CGPDFArrayGetObject(_:_:_:)`](cgpdfarraygetobject(______)~42d612.md) — Returns whether an object at a given index in a PDF array is a PDF object and, if so, retrieves that object.
- [`CGPDFArrayGetStream(_:_:_:)`](cgpdfarraygetstream(______)~241211.md) — Returns whether an object at a given index in a PDF array is a PDF stream and, if so, retrieves that stream.
- [`CGPDFArrayGetString(_:_:_:)`](cgpdfarraygetstring(______)~e91977.md) — Returns whether an object at a given index in a PDF array is a PDF string and, if so, retrieves that string.

### Data Types

- [`CGPDFArrayRef`](cgpdfarrayref.md) — An opaque type that encapsulates a PDF array.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)
