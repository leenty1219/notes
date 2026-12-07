---
title: "init(sampleBuffer:)"
path: /documentation/avfoundation/avtimedmetadatagroup/init(samplebuffer:)-bjuo
url: https://developer.apple.com/documentation/avfoundation/avtimedmetadatagroup/init(samplebuffer:)-bjuo
kind: init
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)"
---

# init(sampleBuffer:)

*Initializer*

**Availability:** iOS 8.0+ (deprecated 27.0), iPadOS 8.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 1.0+ (deprecated 27.0)

```swift
init?(sampleBuffer: CMSampleBuffer)
```

## Parameters

- `sampleBuffer`: A CMSampleBuffer with media type kCMMediaType_Metadata.

## Return Value

An instance of AVTimedMetadataGroup.

## Discussion

Initializes an instance of AVTimedMetadataGroup with a sample buffer.

## See Also

### Creating a timed metadata group

- [`init(sampleBuffer:)`](init(samplebuffer_)-6atlv~246420.md) — Creates a timed metadata group with a sample buffer.
- [`init(items:timeRange:)`](init(items_timerange_)~86eb86.md) — Creates a timed metadata group initialized with the given metadata items.
