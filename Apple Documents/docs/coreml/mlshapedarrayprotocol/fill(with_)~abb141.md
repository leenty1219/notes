---
title: "fill(with:)"
path: /documentation/coreml/mlshapedarrayprotocol/fill(with:)
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/fill(with:)
kind: method
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# fill(with:)

*Instance Method*

Fills the array with a value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
mutating func fill(with value: Self.Scalar)
```

## Parameters

- `value`: The filling value

## See Also

### Modifying a shaped array type

- [`withUnsafeMutableShapedBufferPointer(_:)`](withunsafemutableshapedbufferpointer(__)~fc1d31.md) — Provides read-write access of the shaped array’s underlying memory to a closure.
