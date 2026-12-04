---
title: "CGPDFScannerPopNumber(_:_:)"
path: /documentation/coregraphics/cgpdfscannerpopnumber(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfscannerpopnumber(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFScannerPopNumber(_:_:)

*Function*

Retrieves a real value object from the scanner stack.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFScannerPopNumber(_ scanner: CGPDFScannerRef, _ value: UnsafeMutablePointer<CGPDFReal>?) -> Bool
```

## Parameters

- `scanner`: A valid scanner object.
- `value`: On output, points to the real value object popped from the scanner stack.

## Return Value

[`true`](../swift/true.md) if the real value is retrieved successfully; otherwise, [`false`](../swift/false.md).

## Discussion

The number retrieved from the scanner can be a real value or an integer value. However, the result is always converted to a value of type [`CGPDFReal`](cgpdfreal.md).

## See Also

### Getting PDF Objects from the Scanner Stack

- [`CGPDFScannerPopObject(_:_:)`](cgpdfscannerpopobject(____)~0e591e.md) — Retrieves an object from the scanner stack.
- [`CGPDFScannerPopBoolean(_:_:)`](cgpdfscannerpopboolean(____)~9a8e7e.md) — Retrieves a Boolean object from the scanner stack.
- [`CGPDFScannerPopInteger(_:_:)`](cgpdfscannerpopinteger(____)~78c380.md) — Retrieves an integer object from the scanner stack.
- [`CGPDFScannerPopName(_:_:)`](cgpdfscannerpopname(____)~e05f8a.md) — Retrieves a character string from the scanner stack.
- [`CGPDFScannerPopString(_:_:)`](cgpdfscannerpopstring(____)~a8b15a.md) — Retrieves a string object from the scanner stack.
- [`CGPDFScannerPopArray(_:_:)`](cgpdfscannerpoparray(____)~ed7116.md) — Retrieves an array object from the scanner stack.
- [`CGPDFScannerPopDictionary(_:_:)`](cgpdfscannerpopdictionary(____)~4d1cf1.md) — Retrieves a PDF dictionary object from the scanner stack.
- [`CGPDFScannerPopStream(_:_:)`](cgpdfscannerpopstream(____)~3d74f2.md) — Retrieves a PDF stream object from the scanner stack.
