---
title: "CGSizeCreateDictionaryRepresentation(_:)"
path: /documentation/coregraphics/cgsizecreatedictionaryrepresentation(_:)
url: https://developer.apple.com/documentation/coregraphics/cgsizecreatedictionaryrepresentation(_:)
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGSizeCreateDictionaryRepresentation(_:)

*Function*

Returns a dictionary representation of the specified size.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func CGSizeCreateDictionaryRepresentation(_ size: CGSize) -> CFDictionary
```

## Parameters

- `size`: A size.

## Return Value

The dictionary representation of the size.

## See Also

### Creating a Dictionary Representation from a Geometric Primitive

- [`CGPointCreateDictionaryRepresentation(_:)`](cgpointcreatedictionaryrepresentation(__)~121328.md) — Returns a dictionary representation of the specified point.
- [`CGRectCreateDictionaryRepresentation(_:)`](cgrectcreatedictionaryrepresentation(__)~4353df.md) — Returns a dictionary representation of the provided rectangle.
