---
title: "init(identityMatrixOfSize:)"
path: /documentation/coreml/mlshapedarrayprotocol/init(identitymatrixofsize:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/init(identitymatrixofsize:)
kind: init
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(identityMatrixOfSize:)

*Initializer*

Initialize as an identity matrix.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(identityMatrixOfSize size: Int)
```

## Parameters

- `size`: The size (order) of the matrix

## Discussion

The initializer creates a shaped array of shape size x size where the contents are zeros except array[scalarAt: x, x], which are ones.

## See Also

### Creating a shaped array type

- [`init(scalars:shape:)`](init(scalars_shape_)~f3f363.md) — Creates a shaped array type from an array of values.
- [`init(repeating:shape:)`](init(repeating_shape_)~775372.md) — Creates a shaped array type that initializes every element to the same value.
- [`init(randomScalarsIn:shape:)`](init(randomscalarsin_shape_)~415905.md) — Initialize the shaped array with random scalar values.
- [`init(bytesNoCopy:shape:deallocator:)`](init(bytesnocopy_shape_deallocator_)~e3a1e4.md) — Creates a shaped array type from a data pointer.
- [`init(bytesNoCopy:shape:strides:deallocator:)`](init(bytesnocopy_shape_strides_deallocator_)~a5c987.md) — Creates a shaped array type from a data pointer with memory strides.
- [`init(unsafeUninitializedShape:initializingWith:)`](init(unsafeuninitializedshape_initializingwith_)~0c9e84.md) — Creates a shaped array type from a shape and a closure that initializes its memory.
