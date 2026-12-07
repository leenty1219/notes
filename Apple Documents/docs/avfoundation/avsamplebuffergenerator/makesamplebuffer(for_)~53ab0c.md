---
title: "makeSampleBuffer(for:)"
path: /documentation/avfoundation/avsamplebuffergenerator/makesamplebuffer(for:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffergenerator/makesamplebuffer(for:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# makeSampleBuffer(for:)

*Instance Method*

Creates a sample buffer, and attempts to load its data asynchronously if requested.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func makeSampleBuffer(for request: AVSampleBufferRequest) throws -> sending CMSampleBuffer
```

## Parameters

- `request`: A sample buffer creation request.

## Return Value

A sample buffer object.

## Discussion

If you created the generator with a `nil` timebase, any associated [`AVSampleBufferRequest`](../avsamplebufferrequest.md) objects default to using a request mode of [`AVSampleBufferRequest.Mode.immediate`](../avsamplebufferrequest/mode-swift.enum/immediate.md).

Call the [`notifyOfDataReady(for:completionHandler:)`](notifyofdataready(for_completionhandler_)~0b841a.md) class method to have the system notify you when sample buffer data is available.

The request may fail based on generator configuration or file format.

## See Also

### Creating a sample buffer

- [`makeBatch()`](makebatch().md) — Creates a batch object to handle generating multiple sample buffers.
- [`makeSampleBuffer(for:addTo:)`](makesamplebuffer(for_addto_)~388803.md) — Creates a sample buffer and attempts to defer I/O for its data.
- [`createSampleBuffer(for:)`](createsamplebuffer(for_)~a7762d.md) — Creates a new sample buffer reference for the specified buffer request. *(deprecated)*
