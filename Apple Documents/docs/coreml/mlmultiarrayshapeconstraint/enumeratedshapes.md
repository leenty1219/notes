---
title: "enumeratedShapes"
path: /documentation/coreml/mlmultiarrayshapeconstraint/enumeratedshapes
url: https://developer.apple.com/documentation/coreml/mlmultiarrayshapeconstraint/enumeratedshapes
kind: property
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# enumeratedShapes

*Instance Property*

Array of allowed shapes for a multiarray feature.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
var enumeratedShapes: [[NSNumber]] { get }
```

## See Also

### Accessing the Constraints

- [`sizeRangeForDimension`](sizerangefordimension.md) — The allowable range for a dimention of the multiarray.
- [`type`](type.md) — The type of the shape constraint.
- [`MLMultiArrayShapeConstraintType`](../mlmultiarrayshapeconstrainttype.md) — The possible types of shape constraints.
