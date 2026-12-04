---
title: "init(bytesNoCopy:shape:strides:deallocator:)"
path: /documentation/coreml/mlshapedarrayprotocol/init(bytesnocopy:shape:strides:deallocator:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/init(bytesnocopy:shape:strides:deallocator:)
kind: init
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(bytesNoCopy:shape:strides:deallocator:)

*Initializer*

Creates a shaped array type from a data pointer with memory strides.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(bytesNoCopy bytes: UnsafeRawPointer, shape: [Int], strides: [Int], deallocator: Data.Deallocator)
```

## Parameters

- `bytes`: An unsafe raw pointer to the data.
- `shape`: An integer array. Each element represents the size of the shaped array’s corresponding dimension.
- `strides`: An integer array. Each element represents the number of memory locations that span the shaped array’s corresponding dimension.
- `deallocator`: A [`Data.Deallocator`](../../foundation/data/deallocator.md).

## See Also

### Creating a shaped array type

- [`init(scalars:shape:)`](init(scalars_shape_)~f3f363.md) — Creates a shaped array type from an array of values.
- [`init(repeating:shape:)`](init(repeating_shape_)~775372.md) — Creates a shaped array type that initializes every element to the same value.
- [`init(identityMatrixOfSize:)`](init(identitymatrixofsize_)~c8e32b.md) — Initialize as an identity matrix.
- [`init(randomScalarsIn:shape:)`](init(randomscalarsin_shape_)~415905.md) — Initialize the shaped array with random scalar values.
- [`init(bytesNoCopy:shape:deallocator:)`](init(bytesnocopy_shape_deallocator_)~e3a1e4.md) — Creates a shaped array type from a data pointer.
- [`init(unsafeUninitializedShape:initializingWith:)`](init(unsafeuninitializedshape_initializingwith_)~0c9e84.md) — Creates a shaped array type from a shape and a closure that initializes its memory.
