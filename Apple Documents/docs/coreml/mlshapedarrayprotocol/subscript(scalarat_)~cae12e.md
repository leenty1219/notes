---
title: "subscript(scalarAt:)"
path: /documentation/coreml/mlshapedarrayprotocol/subscript(scalarat:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/subscript(scalarat:)
kind: subscript
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(scalarAt:)

*Instance Subscript*

Accesses an element and a multidimensional location.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
subscript<C>(scalarAt indices: C) -> Self.Scalar where C : Collection, C.Element == Int { get set }
```

## Parameters

- `indices`: An integer collection that represents a position in the shaped array in which each integer is an index in the corresponding dimension.

## Default Implementations

### MLShapedArrayProtocol Implementations

- [`subscript(scalarAt:)`](subscript(scalarat_)-6yvwm~a106ee.md) — The scalar value at the indices.

## See Also

### Accessing elements

- [`subscript(_:)`](subscript(__)~a99b68.md) — A slice of the shaped array for the selected leading axes.
