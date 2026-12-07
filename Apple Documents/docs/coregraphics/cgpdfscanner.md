---
title: "CGPDFScanner"
path: /documentation/coregraphics/cgpdfscanner
url: https://developer.apple.com/documentation/coregraphics/cgpdfscanner
kind: collectionGroup
module: Core Graphics
---

# CGPDFScanner

*API Collection*

A parser object for handling content and operators in a PDF content stream.

## Overview

You can set up the PDF scanner object to invoke callbacks when it encounters specific PDF operators in the stream.

This object is not derived from `CFType`. In Objective-C, use [`CGPDFScannerRetain(_:)`](cgpdfscannerretain(__)~0bf6a6.md) and [`CGPDFScannerRelease(_:)`](cgpdfscannerrelease(__)~4cbc8f.md) to manage the retain count of [`CGPDFScannerRef`](cgpdfscannerref.md) instances; do not use [`CFRetain`](../corefoundation/cfretain.md) and [`CFRelease`](../corefoundation/cfrelease.md).

## Topics

### Creating a PDF Scanner Object

- [`CGPDFScannerCreate(_:_:_:)`](cgpdfscannercreate(______)~6d4786.md) — Creates a PDF scanner.

### Retaining and Releasing PDF Scanner Objects

- [`CGPDFScannerRetain(_:)`](cgpdfscannerretain(__)~0bf6a6.md) — Increments the retain count of a scanner object.
- [`CGPDFScannerRelease(_:)`](cgpdfscannerrelease(__)~4cbc8f.md) — Decrements the retain count of a scanner object.

### Parsing Content

- [`CGPDFScannerScan(_:)`](cgpdfscannerscan(__)~50db3b.md) — Parses the content stream of a PDF scanner object.
- [`CGPDFScannerGetContentStream(_:)`](cgpdfscannergetcontentstream(__)~416e61.md) — Returns the content stream associated with a PDF scanner object.

### Getting PDF Objects from the Scanner Stack

- [`CGPDFScannerPopObject(_:_:)`](cgpdfscannerpopobject(____)~0e591e.md) — Retrieves an object from the scanner stack.
- [`CGPDFScannerPopBoolean(_:_:)`](cgpdfscannerpopboolean(____)~9a8e7e.md) — Retrieves a Boolean object from the scanner stack.
- [`CGPDFScannerPopInteger(_:_:)`](cgpdfscannerpopinteger(____)~78c380.md) — Retrieves an integer object from the scanner stack.
- [`CGPDFScannerPopNumber(_:_:)`](cgpdfscannerpopnumber(____)~394da3.md) — Retrieves a real value object from the scanner stack.
- [`CGPDFScannerPopName(_:_:)`](cgpdfscannerpopname(____)~e05f8a.md) — Retrieves a character string from the scanner stack.
- [`CGPDFScannerPopString(_:_:)`](cgpdfscannerpopstring(____)~a8b15a.md) — Retrieves a string object from the scanner stack.
- [`CGPDFScannerPopArray(_:_:)`](cgpdfscannerpoparray(____)~ed7116.md) — Retrieves an array object from the scanner stack.
- [`CGPDFScannerPopDictionary(_:_:)`](cgpdfscannerpopdictionary(____)~4d1cf1.md) — Retrieves a PDF dictionary object from the scanner stack.
- [`CGPDFScannerPopStream(_:_:)`](cgpdfscannerpopstream(____)~3d74f2.md) — Retrieves a PDF stream object from the scanner stack.

### Data Types

- [`CGPDFScannerRef`](cgpdfscannerref.md) — A type used to parse a PDF content stream.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)
