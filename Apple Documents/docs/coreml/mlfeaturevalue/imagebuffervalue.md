---
title: "imageBufferValue"
path: /documentation/coreml/mlfeaturevalue/imagebuffervalue
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/imagebuffervalue
kind: property
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# imageBufferValue

*Instance Property*

The underlying image of the feature value as a pixel buffer.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var imageBufferValue: CVPixelBuffer? { get }
```

## See Also

### Accessing the feature’s value

- [`isUndefined`](isundefined.md) — A Boolean value that indicates whether the feature value is undefined or missing.
- [`int64Value`](int64value.md) — The underlying integer of the feature value.
- [`doubleValue`](doublevalue.md) — The underlying double of the feature value.
- [`stringValue`](stringvalue.md) — The underlying string of the feature value.
- [`shapedArrayValue(of:)`](shapedarrayvalue(of_)~c20e49.md) — Returns the underlying shaped array of the feature value.
- [`multiArrayValue`](multiarrayvalue.md) — The underlying multiarray of the feature value.
- [`sequenceValue`](sequencevalue.md) — The underlying sequence of the feature value.
- [`dictionaryValue`](dictionaryvalue.md) — The underlying dictionary of the feature value.
