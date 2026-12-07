---
title: "nsDirectionalEdgeInsets(for:)"
path: /documentation/foundation/nscoder/nsdirectionaledgeinsets(for:)
url: https://developer.apple.com/documentation/foundation/nscoder/nsdirectionaledgeinsets(for:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# nsDirectionalEdgeInsets(for:)

*Type Method*

Returns a directional edge insets structure based on data in the specified string.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func nsDirectionalEdgeInsets(for string: String) -> NSDirectionalEdgeInsets
```

## Parameters

- `string`: A string whose contents are of the form “{top, leading, bottom, trailing}”, where top, leading, bottom, trailing are the floating-point component values of the [`NSDirectionalEdgeInsets`](../../appkit/nsdirectionaledgeinsets.md) structure. An example of a valid string is “`{3.0,8.0,3.0,5.0}`”. The string is not localized, so items are always separated with a comma.

## Return Value

A directional edge insets data structure. If the string is not well-formed, the function returns [`NSDirectionalEdgeInsetsZero`](../../appkit/nsdirectionaledgeinsetszero.md).

## See Also

### Representing Geometric Types as Strings

- [`cgAffineTransform(for:)`](cgaffinetransform(for_)~7f3055.md) — Returns a Core Graphics affine transform structure corresponding to the data in a given string.
- [`cgPoint(for:)`](cgpoint(for_)~10a540.md) — Returns a Core Graphics point structure corresponding to the data in a given string.
- [`cgRect(for:)`](cgrect(for_)~416f7c.md) — Returns a Core Graphics rectangle structure corresponding to the data in a given string.
- [`cgSize(for:)`](cgsize(for_)~beca97.md) — Returns a Core Graphics size structure corresponding to the data in a given string.
- [`cgVector(for:)`](cgvector(for_)~3b5a5a.md) — Returns a Core Graphics vector corresponding to the data in a given string.
- [`uiEdgeInsets(for:)`](uiedgeinsets(for_)~5ba0ae.md) — Returns a UIKit edge insets structure based on the data in the specified string.
- [`uiOffset(for:)`](uioffset(for_)~d2728f.md) — Returns a UIKit offset structure corresponding to the data in a given string.
- [`string(for:)`](string(for_)-4qz0a~8adcd3.md) — Returns a string formatted to contain the data from a rectangle.
- [`string(for:)`](string(for_)-4omzv~59e861.md) — Returns a string formatted to contain the data from a vector data structure.
- [`string(for:)`](string(for_)-6yx6n~e8d513.md) — Returns a string formatted to contain the data from an affine transform.
- [`string(for:)`](string(for_)-6ix86~a44b08.md) — Returns a string formatted to contain the data from a point.
- [`string(for:)`](string(for_)-2f1xb~c86020.md) — Returns a string formatted to contain the data from a size data structure.
- [`string(for:)`](string(for_)-hp8b~6f65a5.md) — Returns a string formatted to contain the data from a directional edge insets structure.
- [`string(for:)`](string(for_)-26b4z~74f213.md) — Returns a string formatted to contain the data from an edge insets structure.
- [`string(for:)`](string(for_)-454dj~e2f920.md) — Returns a string formatted to contain the data from an offset structure.
