---
title: "shapedArrayValue(of:)"
path: /documentation/coreml/mlsendablefeaturevalue/shapedarrayvalue(of:)
url: https://developer.apple.com/documentation/coreml/mlsendablefeaturevalue/shapedarrayvalue(of:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# shapedArrayValue(of:)

*Instance Method*

Returns the shaped array value, if the contained value is a shaped array of the specified type.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func shapedArrayValue<Scalar>(of type: Scalar.Type) -> MLShapedArray<Scalar>? where Scalar : MLShapedArrayScalar
```
