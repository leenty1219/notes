---
title: "CGSizeMakeWithDictionaryRepresentation(_:_:)"
path: /documentation/coregraphics/cgsizemakewithdictionaryrepresentation(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgsizemakewithdictionaryrepresentation(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGSizeMakeWithDictionaryRepresentation(_:_:)

*Function*

Fills in a size using the contents of the specified dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGSizeMakeWithDictionaryRepresentation(_ dict: CFDictionary, _ size: UnsafeMutablePointer<CGSize>) -> Bool
```

## Parameters

- `dict`: A dictionary that was previously returned from the function [`CGSizeCreateDictionaryRepresentation(_:)`](cgsizecreatedictionaryrepresentation(__)~b24b99.md).
- `size`: On return, the size created from the specified dictionary.

## Return Value

[`true`](../swift/true.md) if successful; otherwise [`false`](../swift/false.md).

## See Also

### Creating a Geometric Primitive from a Dictionary Representation

- [`CGPointMakeWithDictionaryRepresentation(_:_:)`](cgpointmakewithdictionaryrepresentation(____)~b36d25.md) — Fills in a point using the contents of the specified dictionary.
- [`CGRectMakeWithDictionaryRepresentation(_:_:)`](cgrectmakewithdictionaryrepresentation(____)~8a7752.md) — Fills in a rectangle using the contents of the specified dictionary.
