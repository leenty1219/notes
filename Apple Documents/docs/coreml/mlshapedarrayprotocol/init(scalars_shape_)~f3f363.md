---
title: "init(scalars:shape:)"
path: /documentation/coreml/mlshapedarrayprotocol/init(scalars:shape:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/init(scalars:shape:)
kind: init
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(scalars:shape:)

*Initializer*

Creates a shaped array type from an array of values.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<S>(scalars: S, shape: [Int]) where S : Sequence, Self.Scalar == S.Element
```

## Parameters

- `scalars`: A sequence of values.
- `shape`: An integer array. Each element represents the size of the shaped array’s corresponding dimension.

## See Also

### Creating a shaped array type

- [`init(repeating:shape:)`](init(repeating_shape_)~775372.md) — Creates a shaped array type that initializes every element to the same value.
- [`init(identityMatrixOfSize:)`](init(identitymatrixofsize_)~c8e32b.md) — Initialize as an identity matrix.
- [`init(randomScalarsIn:shape:)`](init(randomscalarsin_shape_)~415905.md) — Initialize the shaped array with random scalar values.
- [`init(bytesNoCopy:shape:deallocator:)`](init(bytesnocopy_shape_deallocator_)~e3a1e4.md) — Creates a shaped array type from a data pointer.
- [`init(bytesNoCopy:shape:strides:deallocator:)`](init(bytesnocopy_shape_strides_deallocator_)~a5c987.md) — Creates a shaped array type from a data pointer with memory strides.
- [`init(unsafeUninitializedShape:initializingWith:)`](init(unsafeuninitializedshape_initializingwith_)~0c9e84.md) — Creates a shaped array type from a shape and a closure that initializes its memory.
