---
title: "CGRectMakeWithDictionaryRepresentation(_:_:)"
path: /documentation/coregraphics/cgrectmakewithdictionaryrepresentation(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgrectmakewithdictionaryrepresentation(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGRectMakeWithDictionaryRepresentation(_:_:)

*Function*

Fills in a rectangle using the contents of the specified dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGRectMakeWithDictionaryRepresentation(_ dict: CFDictionary, _ rect: UnsafeMutablePointer<CGRect>) -> Bool
```

## Parameters

- `dict`: A dictionary that was previously returned from the function [`CGRectCreateDictionaryRepresentation(_:)`](cgrectcreatedictionaryrepresentation(__)~4353df.md).
- `rect`: On return, the rectangle created from the specified dictionary.

## Return Value

[`true`](../swift/true.md) if successful; otherwise [`false`](../swift/false.md).

## See Also

### Creating a Geometric Primitive from a Dictionary Representation

- [`CGPointMakeWithDictionaryRepresentation(_:_:)`](cgpointmakewithdictionaryrepresentation(____)~b36d25.md) — Fills in a point using the contents of the specified dictionary.
- [`CGSizeMakeWithDictionaryRepresentation(_:_:)`](cgsizemakewithdictionaryrepresentation(____)~ac3460.md) — Fills in a size using the contents of the specified dictionary.
