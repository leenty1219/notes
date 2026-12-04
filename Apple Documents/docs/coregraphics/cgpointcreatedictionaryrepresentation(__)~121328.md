---
title: "CGPointCreateDictionaryRepresentation(_:)"
path: /documentation/coregraphics/cgpointcreatedictionaryrepresentation(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpointcreatedictionaryrepresentation(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPointCreateDictionaryRepresentation(_:)

*Function*

Returns a dictionary representation of the specified point.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGPointCreateDictionaryRepresentation(_ point: CGPoint) -> CFDictionary
```

## Parameters

- `point`: A point.

## Return Value

The dictionary representation of the point.

## See Also

### Creating a Dictionary Representation from a Geometric Primitive

- [`CGSizeCreateDictionaryRepresentation(_:)`](cgsizecreatedictionaryrepresentation(__)~b24b99.md) — Returns a dictionary representation of the specified size.
- [`CGRectCreateDictionaryRepresentation(_:)`](cgrectcreatedictionaryrepresentation(__)~4353df.md) — Returns a dictionary representation of the provided rectangle.
