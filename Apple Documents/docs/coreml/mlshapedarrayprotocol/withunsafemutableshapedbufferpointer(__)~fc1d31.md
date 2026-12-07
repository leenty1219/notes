---
title: "withUnsafeMutableShapedBufferPointer(_:)"
path: /documentation/coreml/mlshapedarrayprotocol/withunsafemutableshapedbufferpointer(_:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/withunsafemutableshapedbufferpointer(_:)
kind: method
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# withUnsafeMutableShapedBufferPointer(_:)

*Instance Method*

Provides read-write access of the shaped array’s underlying memory to a closure.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func withUnsafeMutableShapedBufferPointer<R>(_ body: (inout UnsafeMutableBufferPointer<Self.Scalar>, [Int], [Int]) throws -> R) rethrows -> R
```

## Parameters

- `body`: A closure that accesses a shaped array’s underlying memory.

## Discussion

The method returns the value your closure returns, if applicable.

## See Also

### Modifying a shaped array type

- [`fill(with:)`](fill(with_)~abb141.md) — Fills the array with a value.
