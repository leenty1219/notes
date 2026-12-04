---
title: "makeBatch()"
path: /documentation/avfoundation/avsamplebuffergenerator/makebatch()
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffergenerator/makebatch()
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# makeBatch()

*Instance Method*

Creates a batch object to handle generating multiple sample buffers.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func makeBatch() -> AVSampleBufferGeneratorBatch
```

## Return Value

An object to batch generate sample buffers.

## Discussion

Generating sample buffers in batches optimizes performance by allowing the system to asynchronously load sample data and optimize I/O when possible.

## See Also

### Creating a sample buffer

- [`makeSampleBuffer(for:)`](makesamplebuffer(for_)~53ab0c.md) — Creates a sample buffer, and attempts to load its data asynchronously if requested.
- [`makeSampleBuffer(for:addTo:)`](makesamplebuffer(for_addto_)~388803.md) — Creates a sample buffer and attempts to defer I/O for its data.
- [`createSampleBuffer(for:)`](createsamplebuffer(for_)~a7762d.md) — Creates a new sample buffer reference for the specified buffer request. *(deprecated)*
