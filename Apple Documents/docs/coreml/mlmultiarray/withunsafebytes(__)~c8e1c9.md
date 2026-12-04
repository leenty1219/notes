---
title: "withUnsafeBytes(_:)"
path: /documentation/coreml/mlmultiarray/withunsafebytes(_:)
url: https://developer.apple.com/documentation/coreml/mlmultiarray/withunsafebytes(_:)
kind: method
module: Core ML
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, tvOS 15.4+, visionOS 1.0+, watchOS 8.5+"
---

# withUnsafeBytes(_:)

*Instance Method*

Calls a given closure with a raw pointer to the multiarray’s storage.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, tvOS 15.4+, visionOS 1.0+, watchOS 8.5+

```swift
func withUnsafeBytes<R>(_ body: (UnsafeRawBufferPointer) throws -> R) rethrows -> R
```

## Parameters

- `body`: A closure with an [`UnsafeRawBufferPointer`](../../swift/unsaferawbufferpointer.md) parameter that points to the storage for the multiarray. This closure takes the following parameter:

  - **`ptr`**: The pointer to the buffer.

## See Also

### Providing buffer access

- [`withUnsafeBufferPointer(ofType:_:)`](withunsafebufferpointer(oftype___)~9923a8.md) — Calls a given closure with a raw pointer to the multiarray’s storage.
- [`withUnsafeMutableBufferPointer(ofType:_:)`](withunsafemutablebufferpointer(oftype___)~b04fe3.md) — Calls a given closure with a raw pointer to the multiarray’s mutable storage.
- [`withUnsafeMutableBytes(_:)`](withunsafemutablebytes(__)~aa7e43.md) — Calls a given closure with a raw pointer to the multiarray’s mutable storage.
