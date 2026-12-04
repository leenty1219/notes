---
title: "isUndefined"
path: /documentation/coreml/mlfeaturevalue/isundefined
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/isundefined
kind: property
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# isUndefined

*Instance Property*

A Boolean value that indicates whether the feature value is undefined or missing.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var isUndefined: Bool { get }
```

## See Also

### Accessing the feature’s value

- [`int64Value`](int64value.md) — The underlying integer of the feature value.
- [`doubleValue`](doublevalue.md) — The underlying double of the feature value.
- [`stringValue`](stringvalue.md) — The underlying string of the feature value.
- [`imageBufferValue`](imagebuffervalue.md) — The underlying image of the feature value as a pixel buffer.
- [`shapedArrayValue(of:)`](shapedarrayvalue(of_)~c20e49.md) — Returns the underlying shaped array of the feature value.
- [`multiArrayValue`](multiarrayvalue.md) — The underlying multiarray of the feature value.
- [`sequenceValue`](sequencevalue.md) — The underlying sequence of the feature value.
- [`dictionaryValue`](dictionaryvalue.md) — The underlying dictionary of the feature value.
