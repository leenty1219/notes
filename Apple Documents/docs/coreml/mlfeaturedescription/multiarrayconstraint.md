---
title: "multiArrayConstraint"
path: /documentation/coreml/mlfeaturedescription/multiarrayconstraint
url: https://developer.apple.com/documentation/coreml/mlfeaturedescription/multiarrayconstraint
kind: property
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# multiArrayConstraint

*Instance Property*

The constraints on a multidimensional array feature.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var multiArrayConstraint: MLMultiArrayConstraint? { get }
```

## See Also

### Accessing feature constraints

- [`stateConstraint`](stateconstraint.md) — The state feature value constraint.
- [`imageConstraint`](imageconstraint.md) — The size and format constraints for an image feature.
- [`MLImageConstraint`](../mlimageconstraint.md) — The width, height, and pixel format constraints of an image feature.
- [`dictionaryConstraint`](dictionaryconstraint.md) — The constraint for a dictionary feature.
- [`MLDictionaryConstraint`](../mldictionaryconstraint.md) — The constraint on the keys for a dictionary feature.
- [`MLMultiArrayConstraint`](../mlmultiarrayconstraint.md) — The shape and data type constraints for a multidimensional array feature.
- [`sequenceConstraint`](sequenceconstraint.md) — The constraints for a sequence feature.
- [`MLSequenceConstraint`](../mlsequenceconstraint.md) — The constraints for a sequence feature.
