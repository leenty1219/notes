---
title: "CGPDFObjectGetValue(_:_:_:)"
path: /documentation/coregraphics/cgpdfobjectgetvalue(_:_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpdfobjectgetvalue(_:_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPDFObjectGetValue(_:_:_:)

*Function*

Returns whether an object is of a given type and if it is, retrieves its value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPDFObjectGetValue(_ object: CGPDFObjectRef, _ type: CGPDFObjectType, _ value: UnsafeMutableRawPointer?) -> Bool
```

## Parameters

- `object`: A PDF object.
- `type`: A PDF object type.
- `value`: If the `object` parameter is a PDF object of the specified type, then on return contains that object, otherwise the value is unspecified.

## Return Value

Returns [`true`](../swift/true.md) if the specified object is a PDF object of the specified type, otherwise [`false`](../swift/false.md).

## Discussion

The function gets the value of the `object` parameter. If the type of `object` is equal to the type specified, then:

- If the `value` parameter is not a null pointer, then the value of `object` is copied to `value`, and the function returns [`true`](../swift/true.md).
- If the `value` parameter is a null pointer, then the function simply returns [`true`](../swift/true.md). This allows you to test whether `object` is of the type specified.

If the type of `object` is [`CGPDFObjectType.integer`](cgpdfobjecttype/integer.md) and `type` is equal to [`CGPDFObjectType.real`](cgpdfobjecttype/real.md), then the value of `object` is converted to floating point, the result copied to `value`, and the function returns [`true`](../swift/true.md). If none of the preceding conditions is met, returns [`false`](../swift/false.md).

## See Also

### Getting Object Types and Values

- [`CGPDFObjectGetType(_:)`](cgpdfobjectgettype(__)~018852.md) — Returns the PDF type identifier of an object.
