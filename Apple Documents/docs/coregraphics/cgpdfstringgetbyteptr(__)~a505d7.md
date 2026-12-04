---
title: "CGPDFStringGetBytePtr(_:)"
path: /documentation/coregraphics/cgpdfstringgetbyteptr(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfstringgetbyteptr(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFStringGetBytePtr(_:)

*Function*

Returns a pointer to the bytes of a PDF string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFStringGetBytePtr(_ string: CGPDFStringRef) -> UnsafePointer<UInt8>?
```

## Parameters

- `string`: A PDF string.

## Return Value

Returns a pointer to the bytes of the specified string. If the string is `NULL`, the function returns `NULL`.

## See Also

### Getting PDF String Data

- [`CGPDFStringGetLength(_:)`](cgpdfstringgetlength(__)~6a56ed.md) — Returns the number of bytes in a PDF string.
