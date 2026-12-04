---
title: "makeSampleBuffer(for:addTo:)"
path: /documentation/avfoundation/avsamplebuffergenerator/makesamplebuffer(for:addto:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffergenerator/makesamplebuffer(for:addto:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# makeSampleBuffer(for:addTo:)

*Instance Method*

Creates a sample buffer and attempts to defer I/O for its data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func makeSampleBuffer(for request: AVSampleBufferRequest, addTo batch: AVSampleBufferGeneratorBatch) throws -> CMSampleBuffer
```

## Parameters

- `request`: A sample buffer creation request.
- `batch`: A batch object to contain the output sample buffer. You must create this object by calling [`makeBatch()`](makebatch().md) on the same instance of [`AVSampleBufferGenerator`](../avsamplebuffergenerator.md) or an error occurs.

## Return Value

A sample buffer.

## Discussion

Call the [`makeDataReady(completionHandler:)`](../avsamplebuffergeneratorbatch/makedataready(completionhandler_)~86512c.md) on [`AVSampleBufferGeneratorBatch`](../avsamplebuffergeneratorbatch.md) once to commence I/O and load sample data for all [`CMSampleBuffer`](../../coremedia/cmsamplebuffer.md) objects in a batch. After loading commences, any subsequent calls to [`makeSampleBuffer(for:addTo:)`](makesamplebuffer(for_addto_)~388803.md) throw an exception.

The generator may defer I/O to fetch sample data depending on the source of the sample data and the generator’s timebase

The request may fail based on generator configuration or file format.

## See Also

### Creating a sample buffer

- [`makeSampleBuffer(for:)`](makesamplebuffer(for_)~53ab0c.md) — Creates a sample buffer, and attempts to load its data asynchronously if requested.
- [`makeBatch()`](makebatch().md) — Creates a batch object to handle generating multiple sample buffers.
- [`createSampleBuffer(for:)`](createsamplebuffer(for_)~a7762d.md) — Creates a new sample buffer reference for the specified buffer request. *(deprecated)*
