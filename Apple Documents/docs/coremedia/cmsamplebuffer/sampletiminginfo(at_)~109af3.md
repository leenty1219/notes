---
title: "sampleTimingInfo(at:)"
path: /documentation/coremedia/cmsamplebuffer/sampletiminginfo(at:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/sampletiminginfo(at:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# sampleTimingInfo(at:)

*Instance Method*

Returns sample timing information for a sample at the specified index.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func sampleTimingInfo(at sampleIndex: CMItemIndex) throws -> CMSampleTimingInfo
```

## Parameters

- `sampleIndex`: The index of the sample to query for sample timing. The system raises an error if the sample index is out of range.

## Return Value

A structure that contains the decode and presentation timestamps of a sample.

## Discussion

The system throws a [`bufferHasNoSampleTimingInfo`](error/bufferhasnosampletiminginfo.md) error if the buffer doesn’t contain sample timing.

## See Also

### Inspecting Duration and Timing

- [`duration`](duration.md) — The total duration of a sample buffer.
- [`decodeTimeStamp`](decodetimestamp.md) — The decode timestamp of the first sample in the buffer.
- [`presentationTimeStamp`](presentationtimestamp.md) — The sample presentation timestamp that’s the earliest numerically in the sample buffer.
- [`outputDuration`](outputduration.md) — The output duration of the sample buffer.
- [`outputDecodeTimeStamp`](outputdecodetimestamp.md) — The output decode timestamp for a sample buffer.
- [`outputPresentationTimeStamp`](outputpresentationtimestamp.md) — The output presentation timestamp of a sample buffer.
- [`setOutputPresentationTimeStamp(_:)`](setoutputpresentationtimestamp(__)~217e2d.md) — Sets an output presentation timestamp to use in place of a calculated value.
- [`sampleTimingInfos()`](sampletiminginfos().md) — Retrieves an array of sample timing information structures that represents each sample in a sample buffer.
- [`outputSampleTimingInfos()`](outputsampletiminginfos().md) — Retrieves an array of output sample timing information structures that represents each sample in a sample buffer.
