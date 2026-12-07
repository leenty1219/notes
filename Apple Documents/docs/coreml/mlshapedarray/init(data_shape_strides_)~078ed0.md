---
title: "init(data:shape:strides:)"
path: /documentation/coreml/mlshapedarray/init(data:shape:strides:)
url: https://developer.apple.com/documentation/coreml/mlshapedarray/init(data:shape:strides:)
kind: init
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(data:shape:strides:)

*Initializer*

Creates a shaped array from a block of data, a shape, and strides.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(data: Data, shape: [Int], strides: [Int])
```

## Parameters

- `data`: The block of data that holds the contents of the shaped array.
- `shape`: The shape of the array.
- `strides`: The strides of the array.

## See Also

### Creating a shaped array from data

- [`init(data:shape:)`](init(data_shape_)~01f314.md) — Creates a shaped array from a block of data and a shape.
