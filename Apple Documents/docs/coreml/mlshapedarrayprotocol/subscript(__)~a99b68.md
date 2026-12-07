---
title: "subscript(_:)"
path: /documentation/coreml/mlshapedarrayprotocol/subscript(_:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/subscript(_:)
kind: subscript
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(_:)

*Instance Subscript*

A slice of the shaped array for the selected leading axes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
subscript<C>(indices: C) -> MLShapedArraySlice<Self.Scalar> where C : Collection, C.Element == Int { get set }
```

## Parameters

- `indices`: The indices to slice the array.

## Overview

The slice has a rank of `self.rank - indices.count`. For example, given a shaped array `m` with the shape being `3 x 3`, `m[[1]]` returns a slice of shape `[3]` with the contents labeld as `x` below.

```
 O  O  O
 x  x  x
 O  O  O
```

## Default Implementations

### MLShapedArrayProtocol Implementations

- [`subscript(_:)`](subscript(__)-23n4b~1ef4d4.md) — A slice of the shaped array for the specified ranges.
- [`subscript(_:)`](subscript(__)-2cxk1~833615.md) — A slice of the shaped array for the selected leading axes.
- [`subscript(_:)`](subscript(__)-2hc37~580476.md) — A slice of the shaped array for the specified ranges.
- [`subscript(_:)`](subscript(__)-3ao6n~03e16c.md)
- [`subscript(_:)`](subscript(__)-5r9r3~57b29a.md) — A slice of the shaped array for the specified ranges.
- [`subscript(_:)`](subscript(__)-70104~81a739.md) — A slice of the shaped array for the specified ranges.
- [`subscript(_:)`](subscript(__)-79cx4~b608dd.md)

## See Also

### Accessing elements

- [`subscript(scalarAt:)`](subscript(scalarat_)~cae12e.md) — Accesses an element and a multidimensional location.
