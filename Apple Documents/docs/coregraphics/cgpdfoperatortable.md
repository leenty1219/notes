---
title: "CGPDFOperatorTable"
path: /documentation/coregraphics/cgpdfoperatortable
url: https://developer.apple.com/documentation/coregraphics/cgpdfoperatortable
kind: collectionGroup
module: Core Graphics
---

# CGPDFOperatorTable

*API Collection*

A set of callback functions for operators used when scanning content in a PDF document.

## Overview

You pass an operator table and a PDF content stream to a CGPDFScanner object. When the scanner parses a PDF operator, Core Graphics invokes your callback for that operator. See also [CGPDFScanner](cgpdfscanner.md) and [CGPDFContentStream](cgpdfcontentstream.md).

> **Note**
>
>  This object is not derived from CFType and therefore you can’t use the Core Foundation base functions on it, such as [`CFRetain`](../corefoundation/cfretain.md) and [`CFRelease`](../corefoundation/cfrelease.md). In Objective-C, handle memory management with [`CGPDFOperatorTableRetain(_:)`](cgpdfoperatortableretain(__)~75cdea.md) and [`CGPDFOperatorTableRelease(_:)`](cgpdfoperatortablerelease(__)~34d78f.md).

For more about PDF operators, see the latest version of *PDF Reference*, Adobe Systems Incorporated.

## Topics

### Creating a PDF Operator Table

- [`CGPDFOperatorTableCreate()`](cgpdfoperatortablecreate().md) — Creates an empty PDF operator table.

### Setting Callback Functions

- [`CGPDFOperatorTableSetCallback(_:_:_:)`](cgpdfoperatortablesetcallback(______)~de3bf5.md) — Sets a callback function for a PDF operator.

### Retaining and Releasing a PDF Operator Table

- [`CGPDFOperatorTableRetain(_:)`](cgpdfoperatortableretain(__)~75cdea.md) — Increments the retain count of a CGPDFOperatorTable object.
- [`CGPDFOperatorTableRelease(_:)`](cgpdfoperatortablerelease(__)~34d78f.md) — Decrements the retain count of a CGPDFOperatorTable object.

### Callbacks

- [`CGPDFOperatorCallback`](cgpdfoperatorcallback.md) — Performs custom processing for PDF operators.

### Data Types

- [`CGPDFOperatorTableRef`](cgpdfoperatortableref.md) — A type that stores callback functions for PDF operators.
