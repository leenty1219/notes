---
title: "CGPDFStringCopyDate(_:)"
path: /documentation/coregraphics/cgpdfstringcopydate(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfstringcopydate(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFStringCopyDate(_:)

*Function*

Converts a string to a date.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFStringCopyDate(_ string: CGPDFStringRef) -> CFDate?
```

## Parameters

- `string`: The string to convert to a date.

## Return Value

A CFDate object.

## Discussion

The PDF specification defines a specific format for strings that represent dates. This function converts strings in that form to CFDate objects.

## See Also

### Converting PDF Strings

- [`CGPDFStringCopyTextString(_:)`](cgpdfstringcopytextstring(__)~2072f2.md) — Returns a CFString object that represents a PDF string as a text string.
