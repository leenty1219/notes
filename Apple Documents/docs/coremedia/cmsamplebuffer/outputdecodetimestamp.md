---
title: "outputDecodeTimeStamp"
path: /documentation/coremedia/cmsamplebuffer/outputdecodetimestamp
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/outputdecodetimestamp
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# outputDecodeTimeStamp

*Instance Property*

The output decode timestamp for a sample buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var outputDecodeTimeStamp: CMTime { get }
```

## Discussion

The system calculates this value as shown below:

`OutputPresentationTimeStamp + ((DecodeTimeStamp - PresentationTimeStamp) / SpeedMultiplier)`

## See Also

### Inspecting Duration and Timing

- [`duration`](duration.md) — The total duration of a sample buffer.
- [`decodeTimeStamp`](decodetimestamp.md) — The decode timestamp of the first sample in the buffer.
- [`presentationTimeStamp`](presentationtimestamp.md) — The sample presentation timestamp that’s the earliest numerically in the sample buffer.
- [`outputDuration`](outputduration.md) — The output duration of the sample buffer.
- [`outputPresentationTimeStamp`](outputpresentationtimestamp.md) — The output presentation timestamp of a sample buffer.
- [`setOutputPresentationTimeStamp(_:)`](setoutputpresentationtimestamp(__)~217e2d.md) — Sets an output presentation timestamp to use in place of a calculated value.
- [`sampleTimingInfos()`](sampletiminginfos().md) — Retrieves an array of sample timing information structures that represents each sample in a sample buffer.
- [`sampleTimingInfo(at:)`](sampletiminginfo(at_)~109af3.md) — Returns sample timing information for a sample at the specified index.
- [`outputSampleTimingInfos()`](outputsampletiminginfos().md) — Retrieves an array of output sample timing information structures that represents each sample in a sample buffer.
