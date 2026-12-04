---
title: "CGPointMakeWithDictionaryRepresentation(_:_:)"
path: /documentation/coregraphics/cgpointmakewithdictionaryrepresentation(_:_:)
url: https://developer.apple.com/documentation/coregraphics/cgpointmakewithdictionaryrepresentation(_:_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPointMakeWithDictionaryRepresentation(_:_:)

*Function*

Fills in a point using the contents of the specified dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPointMakeWithDictionaryRepresentation(_ dict: CFDictionary, _ point: UnsafeMutablePointer<CGPoint>) -> Bool
```

## Parameters

- `dict`: A dictionary that was previously returned from the function [`CGPointCreateDictionaryRepresentation(_:)`](cgpointcreatedictionaryrepresentation(__)~121328.md).
- `point`: On return, the point created from the provided dictionary.

## Return Value

[`true`](../swift/true.md) if successful; otherwise [`false`](../swift/false.md).

## See Also

### Creating a Geometric Primitive from a Dictionary Representation

- [`CGSizeMakeWithDictionaryRepresentation(_:_:)`](cgsizemakewithdictionaryrepresentation(____)~ac3460.md) — Fills in a size using the contents of the specified dictionary.
- [`CGRectMakeWithDictionaryRepresentation(_:_:)`](cgrectmakewithdictionaryrepresentation(____)~8a7752.md) — Fills in a rectangle using the contents of the specified dictionary.
