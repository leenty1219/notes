---
title: "init(data:shape:)"
path: /documentation/coreml/mlshapedarray/init(data:shape:)
url: https://developer.apple.com/documentation/coreml/mlshapedarray/init(data:shape:)
kind: init
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(data:shape:)

*Initializer*

Creates a shaped array from a block of data and a shape.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(data: Data, shape: [Int])
```

## Parameters

- `data`: The block of data that holds the contents of the shaped array.
- `shape`: The shape of the array.

## See Also

### Creating a shaped array from data

- [`init(data:shape:strides:)`](init(data_shape_strides_)~078ed0.md) — Creates a shaped array from a block of data, a shape, and strides.
