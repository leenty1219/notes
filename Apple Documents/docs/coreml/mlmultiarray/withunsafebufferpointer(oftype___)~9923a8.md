---
title: "withUnsafeBufferPointer(ofType:_:)"
path: /documentation/coreml/mlmultiarray/withunsafebufferpointer(oftype:_:)
url: https://developer.apple.com/documentation/coreml/mlmultiarray/withunsafebufferpointer(oftype:_:)
kind: method
module: Core ML
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, tvOS 15.4+, visionOS 1.0+, watchOS 8.5+"
---

# withUnsafeBufferPointer(ofType:_:)

*Instance Method*

Calls a given closure with a raw pointer to the multiarray’s storage.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, tvOS 15.4+, visionOS 1.0+, watchOS 8.5+

```swift
func withUnsafeBufferPointer<S, R>(ofType type: S.Type, _ body: (UnsafeBufferPointer<S>) throws -> R) rethrows -> R where S : MLShapedArrayScalar
```

## Parameters

- `type`: The element type of the buffer passed in the body. This must be a Swift primitive type equivalent to `dataType`. This closure takes the following parameter:

  - **`ptr`**: The pointer to the buffer.
- `body`: A closure with an [`UnsafeBufferPointer`](../../swift/unsafebufferpointer.md) parameter that points to the storage for the multiarray.

## Discussion

The buffer contains a collection of `int32`, `float16`, `float32`, or `float64` values, depending on the multiarray’s data type. It may not store these scalar values contiguously; use [`strides`](strides.md) to get the buffer layout.

## See Also

### Providing buffer access

- [`withUnsafeBytes(_:)`](withunsafebytes(__)~c8e1c9.md) — Calls a given closure with a raw pointer to the multiarray’s storage.
- [`withUnsafeMutableBufferPointer(ofType:_:)`](withunsafemutablebufferpointer(oftype___)~b04fe3.md) — Calls a given closure with a raw pointer to the multiarray’s mutable storage.
- [`withUnsafeMutableBytes(_:)`](withunsafemutablebytes(__)~aa7e43.md) — Calls a given closure with a raw pointer to the multiarray’s mutable storage.
