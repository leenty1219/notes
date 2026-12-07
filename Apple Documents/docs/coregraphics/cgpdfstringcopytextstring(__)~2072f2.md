---
title: "CGPDFStringCopyTextString(_:)"
path: /documentation/coregraphics/cgpdfstringcopytextstring(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfstringcopytextstring(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFStringCopyTextString(_:)

*Function*

Returns a CFString object that represents a PDF string as a text string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFStringCopyTextString(_ string: CGPDFStringRef) -> CFString?
```

## Parameters

- `string`: A PDF string. If this value is `NULL`, it will cause an error.

## Return Value

Returns a CFString object that represents the specified PDF string as a text string. You are responsible for releasing this object.

## See Also

### Converting PDF Strings

- [`CGPDFStringCopyDate(_:)`](cgpdfstringcopydate(__)~09658b.md) — Converts a string to a date.
