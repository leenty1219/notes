---
title: "init(sampleBuffer:)"
path: /documentation/avfoundation/avtimedmetadatagroup/init(samplebuffer:)-6atlv
url: https://developer.apple.com/documentation/avfoundation/avtimedmetadatagroup/init(samplebuffer:)-6atlv
kind: init
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(sampleBuffer:)

*Initializer*

Creates a timed metadata group with a sample buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
convenience init?(sampleBuffer: CMReadySampleBuffer<CMSampleBuffer.DynamicContent>)
```

## Parameters

- `sampleBuffer`: A [`CMReadySampleBuffer`](../../coremedia/cmreadysamplebuffer.md) with media type [`kCMMediaType_Metadata`](../../coremedia/kcmmediatype_metadata.md).

## Return Value

An instance of `AVTimedMetadataGroup`.

## See Also

### Creating a timed metadata group

- [`init(items:timeRange:)`](init(items_timerange_)~86eb86.md) — Creates a timed metadata group initialized with the given metadata items.
- [`init(sampleBuffer:)`](init(samplebuffer_)-bjuo~aaa529.md) *(deprecated)*
