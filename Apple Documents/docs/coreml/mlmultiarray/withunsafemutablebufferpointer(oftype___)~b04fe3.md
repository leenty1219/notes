---
title: "withUnsafeMutableBufferPointer(ofType:_:)"
path: /documentation/coreml/mlmultiarray/withunsafemutablebufferpointer(oftype:_:)
url: https://developer.apple.com/documentation/coreml/mlmultiarray/withunsafemutablebufferpointer(oftype:_:)
kind: method
module: Core ML
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, tvOS 15.4+, visionOS 1.0+, watchOS 8.5+"
---

# withUnsafeMutableBufferPointer(ofType:_:)

*Instance Method*

Calls a given closure with a raw pointer to the multiarray’s mutable storage.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, tvOS 15.4+, visionOS 1.0+, watchOS 8.5+

```swift
func withUnsafeMutableBufferPointer<S, R>(ofType type: S.Type, _ body: (UnsafeMutableBufferPointer<S>, [Int]) throws -> R) rethrows -> R where S : MLShapedArrayScalar
```

## Parameters

- `type`: The element type of the buffer passed in the body. This must be a Swift primitive type equivalent to `dataType`.
- `body`: A closure with an [`UnsafeMutableBufferPointer`](../../swift/unsafemutablebufferpointer.md) parameter that points to the storage for the multiarray and its strides. This closure takes the following parameters:

  - **`ptr`**: The pointer to the buffer.
- **`strides`**: The strides of the buffer in scalars. Note that this may be different from `strides`’s value prior to this method invocation.

## Discussion

The buffer contains a collection of `int32`, `float16`, `float32`, or `float64` values, depending on the multiarray’s data type. It may not store these scalar values contiguously; use `strides` to get the buffer layout.

## See Also

### Providing buffer access

- [`withUnsafeBufferPointer(ofType:_:)`](withunsafebufferpointer(oftype___)~9923a8.md) — Calls a given closure with a raw pointer to the multiarray’s storage.
- [`withUnsafeBytes(_:)`](withunsafebytes(__)~c8e1c9.md) — Calls a given closure with a raw pointer to the multiarray’s storage.
- [`withUnsafeMutableBytes(_:)`](withunsafemutablebytes(__)~aa7e43.md) — Calls a given closure with a raw pointer to the multiarray’s mutable storage.
