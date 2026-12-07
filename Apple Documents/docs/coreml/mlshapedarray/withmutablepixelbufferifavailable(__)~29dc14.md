---
title: "withMutablePixelBufferIfAvailable(_:)"
path: /documentation/coreml/mlshapedarray/withmutablepixelbufferifavailable(_:)
url: https://developer.apple.com/documentation/coreml/mlshapedarray/withmutablepixelbufferifavailable(_:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# withMutablePixelBufferIfAvailable(_:)

*Instance Method*

Writes to the underlying pixel buffer.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
mutating func withMutablePixelBufferIfAvailable<R>(_ body: (CVPixelBuffer) throws -> R) rethrows -> R?
```

## Parameters

- `body`: The closure to run with the pixel buffer.

## Discussion

Use this method to writes the contents of the underlying pixel buffer.

```swift
let array = MLShapedArray<Float16>(mutating: pixelBuffer, shape: [2, 3])
array.withMutablePixelBuffer { backingPixelBuffer in
     // write backingPixelBuffer here.
}
```

## See Also

### Reading and writing the pixel buffer

- [`withPixelBufferIfAvailable(_:)`](withpixelbufferifavailable(__)~f73b5d.md) — Reads the underlying pixel buffer.
