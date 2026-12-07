---
title: "imageConstraint"
path: /documentation/coreml/mlfeaturedescription/imageconstraint
url: https://developer.apple.com/documentation/coreml/mlfeaturedescription/imageconstraint
kind: property
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# imageConstraint

*Instance Property*

The size and format constraints for an image feature.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var imageConstraint: MLImageConstraint? { get }
```

## See Also

### Accessing feature constraints

- [`stateConstraint`](stateconstraint.md) — The state feature value constraint.
- [`MLImageConstraint`](../mlimageconstraint.md) — The width, height, and pixel format constraints of an image feature.
- [`dictionaryConstraint`](dictionaryconstraint.md) — The constraint for a dictionary feature.
- [`MLDictionaryConstraint`](../mldictionaryconstraint.md) — The constraint on the keys for a dictionary feature.
- [`multiArrayConstraint`](multiarrayconstraint.md) — The constraints on a multidimensional array feature.
- [`MLMultiArrayConstraint`](../mlmultiarrayconstraint.md) — The shape and data type constraints for a multidimensional array feature.
- [`sequenceConstraint`](sequenceconstraint.md) — The constraints for a sequence feature.
- [`MLSequenceConstraint`](../mlsequenceconstraint.md) — The constraints for a sequence feature.
