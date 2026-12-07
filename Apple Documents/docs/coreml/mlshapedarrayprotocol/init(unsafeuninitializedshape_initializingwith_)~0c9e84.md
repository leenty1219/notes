---
title: "init(unsafeUninitializedShape:initializingWith:)"
path: /documentation/coreml/mlshapedarrayprotocol/init(unsafeuninitializedshape:initializingwith:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/init(unsafeuninitializedshape:initializingwith:)
kind: init
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(unsafeUninitializedShape:initializingWith:)

*Initializer*

Creates a shaped array type from a shape and a closure that initializes its memory.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(unsafeUninitializedShape shape: [Int], initializingWith initializer: (inout UnsafeMutableBufferPointer<Self.Scalar>, [Int]) throws -> Void) rethrows
```

## Parameters

- `shape`: An integer array. Each element represents the size of the shaped array’s corresponding dimension.
- `initializer`: A closure you provide that initializes the shaped array’s underlying memory. The initializer calls your closure with a pointer to the memory and an array of strides that correspond to the shaped array’s dimensions.

## See Also

### Creating a shaped array type

- [`init(scalars:shape:)`](init(scalars_shape_)~f3f363.md) — Creates a shaped array type from an array of values.
- [`init(repeating:shape:)`](init(repeating_shape_)~775372.md) — Creates a shaped array type that initializes every element to the same value.
- [`init(identityMatrixOfSize:)`](init(identitymatrixofsize_)~c8e32b.md) — Initialize as an identity matrix.
- [`init(randomScalarsIn:shape:)`](init(randomscalarsin_shape_)~415905.md) — Initialize the shaped array with random scalar values.
- [`init(bytesNoCopy:shape:deallocator:)`](init(bytesnocopy_shape_deallocator_)~e3a1e4.md) — Creates a shaped array type from a data pointer.
- [`init(bytesNoCopy:shape:strides:deallocator:)`](init(bytesnocopy_shape_strides_deallocator_)~a5c987.md) — Creates a shaped array type from a data pointer with memory strides.
