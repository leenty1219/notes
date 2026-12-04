---
title: "sequential(presentationTimeOfFirstSample:uniformDuration:decodeTimeOfFirstSample:)"
path: /documentation/coremedia/cmsamplebuffer/timingpersample/sequential(presentationtimeoffirstsample:uniformduration:decodetimeoffirstsample:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/timingpersample/sequential(presentationtimeoffirstsample:uniformduration:decodetimeoffirstsample:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# sequential(presentationTimeOfFirstSample:uniformDuration:decodeTimeOfFirstSample:)

*Type Method*

All samples are adjacent to each other and have the same duration.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func sequential(presentationTimeOfFirstSample: CMTime, uniformDuration: CMTime, decodeTimeOfFirstSample: CMTime = .invalid) -> CMSampleBuffer.TimingPerSample
```

## Parameters

- `presentationTimeOfFirstSample`: Time at which the first sample is presented.
- `uniformDuration`: Duration shared by ever sample in the sample buffer.
- `decodeTimeOfFirstSample`: Time at which the first sample is decoded. Samples must have the same decode and presentation order.
