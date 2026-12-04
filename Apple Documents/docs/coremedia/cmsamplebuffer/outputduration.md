---
title: "outputDuration"
path: /documentation/coremedia/cmsamplebuffer/outputduration
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/outputduration
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# outputDuration

*Instance Property*

The output duration of the sample buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var outputDuration: CMTime { get }
```

## Discussion

This value is the duration minus any trimmed duration divided by multiplier:

`(Duration - TrimDurationAtStart - TrimDurationAtEnd) / SpeedMultiplier`

This value is [`invalid`](../cmtime/invalid.md) if there’s an error.

``

## See Also

### Inspecting Duration and Timing

- [`duration`](duration.md) — The total duration of a sample buffer.
- [`decodeTimeStamp`](decodetimestamp.md) — The decode timestamp of the first sample in the buffer.
- [`presentationTimeStamp`](presentationtimestamp.md) — The sample presentation timestamp that’s the earliest numerically in the sample buffer.
- [`outputDecodeTimeStamp`](outputdecodetimestamp.md) — The output decode timestamp for a sample buffer.
- [`outputPresentationTimeStamp`](outputpresentationtimestamp.md) — The output presentation timestamp of a sample buffer.
- [`setOutputPresentationTimeStamp(_:)`](setoutputpresentationtimestamp(__)~217e2d.md) — Sets an output presentation timestamp to use in place of a calculated value.
- [`sampleTimingInfos()`](sampletiminginfos().md) — Retrieves an array of sample timing information structures that represents each sample in a sample buffer.
- [`sampleTimingInfo(at:)`](sampletiminginfo(at_)~109af3.md) — Returns sample timing information for a sample at the specified index.
- [`outputSampleTimingInfos()`](outputsampletiminginfos().md) — Retrieves an array of output sample timing information structures that represents each sample in a sample buffer.
