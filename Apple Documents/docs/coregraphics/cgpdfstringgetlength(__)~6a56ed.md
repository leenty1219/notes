---
title: "CGPDFStringGetLength(_:)"
path: /documentation/coregraphics/cgpdfstringgetlength(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfstringgetlength(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFStringGetLength(_:)

*Function*

Returns the number of bytes in a PDF string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFStringGetLength(_ string: CGPDFStringRef) -> Int
```

## Parameters

- `string`: A PDF string.

## Return Value

Returns the number of bytes referenced by the string, or `0` if the string is `NULL`.

## See Also

### Getting PDF String Data

- [`CGPDFStringGetBytePtr(_:)`](cgpdfstringgetbyteptr(__)~a505d7.md) — Returns a pointer to the bytes of a PDF string.
