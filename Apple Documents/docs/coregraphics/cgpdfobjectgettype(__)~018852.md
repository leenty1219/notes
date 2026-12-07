---
title: "CGPDFObjectGetType(_:)"
path: /documentation/coregraphics/cgpdfobjectgettype(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfobjectgettype(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFObjectGetType(_:)

*Function*

Returns the PDF type identifier of an object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFObjectGetType(_ object: CGPDFObjectRef) -> CGPDFObjectType
```

## Parameters

- `object`: A PDF object. If the value if not a PDF object, the behavior is unspecified.

## Return Value

Returns the type of the `object` parameter. See [Abstract Types for PDF Document Content](cgpdfdocument.md#Abstract-Types-for-PDF-Document-Content).

## See Also

### Getting Object Types and Values

- [`CGPDFObjectGetValue(_:_:_:)`](cgpdfobjectgetvalue(______)~e200b3.md) — Returns whether an object is of a given type and if it is, retrieves its value.
