---
title: "createSampleBuffer(for:)"
path: /documentation/avfoundation/avsamplebuffergenerator/createsamplebuffer(for:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffergenerator/createsamplebuffer(for:)
kind: method
module: AVFoundation
platforms: "macOS 10.10+ (deprecated 13.0)"
---

# createSampleBuffer(for:)

*Instance Method*

Creates a new sample buffer reference for the specified buffer request.

**Availability:** macOS 10.10+ (deprecated 13.0)

```swift
func createSampleBuffer(for request: AVSampleBufferRequest) -> CMSampleBuffer?
```

## Parameters

- `request`: The sample buffer request.

## Return Value

Returns a new `CMSampleBufferRef`.

## Discussion

It is an error to use an `AVSampleBufferRequest` object with mode set to `AVSampleBufferRequestModeScheduled` when the `AVSampleBufferGenerator` was created with a `NULL` timebase.

## See Also

### Creating a sample buffer

- [`makeSampleBuffer(for:)`](makesamplebuffer(for_)~53ab0c.md) — Creates a sample buffer, and attempts to load its data asynchronously if requested.
- [`makeBatch()`](makebatch().md) — Creates a batch object to handle generating multiple sample buffers.
- [`makeSampleBuffer(for:addTo:)`](makesamplebuffer(for_addto_)~388803.md) — Creates a sample buffer and attempts to defer I/O for its data.
