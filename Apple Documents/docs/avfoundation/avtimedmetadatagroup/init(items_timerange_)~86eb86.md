---
title: "init(items:timeRange:)"
path: /documentation/avfoundation/avtimedmetadatagroup/init(items:timerange:)
url: https://developer.apple.com/documentation/avfoundation/avtimedmetadatagroup/init(items:timerange:)
kind: init
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# init(items:timeRange:)

*Initializer*

Creates a timed metadata group initialized with the given metadata items.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
init(items: [AVMetadataItem], timeRange: CMTimeRange)
```

## Parameters

- `items`: An array of [`AVMetadataItem`](../avmetadataitem.md) objects.
- `timeRange`: The time range of the metadata contained in `items`.

## Return Value

A metadata group initialized with `items`.

## See Also

### Creating a timed metadata group

- [`init(sampleBuffer:)`](init(samplebuffer_)-6atlv~246420.md) — Creates a timed metadata group with a sample buffer.
- [`init(sampleBuffer:)`](init(samplebuffer_)-bjuo~aaa529.md) *(deprecated)*
