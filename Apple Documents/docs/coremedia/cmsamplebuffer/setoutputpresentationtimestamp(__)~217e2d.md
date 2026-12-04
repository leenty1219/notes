---
title: "setOutputPresentationTimeStamp(_:)"
path: /documentation/coremedia/cmsamplebuffer/setoutputpresentationtimestamp(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/setoutputpresentationtimestamp(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# setOutputPresentationTimeStamp(_:)

*Instance Method*

Sets an output presentation timestamp to use in place of a calculated value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func setOutputPresentationTimeStamp(_ pts: CMTime) throws
```

## Parameters

- `pts`: The output presentation timestamp.

## Discussion

This value is the time at which the system should present the decoded, trimmed, stretched and possibly reversed samples. By default, retrieving the value of the `outputPresentationTimeStamp` property calculates the time dynamically. You can use this method to set a specific value for `outputPresentationTimeStamp`.

For general forward playback in a scaled edit, calculate the timestamp as follows:

`((PresentationTimeStamp + TrimDurationAtStart - EditStartMediaTime) / EditSpeedMultiplier) + EditStartTrackTime`

For general reversed playback, calculate the timestamp as shown below:

`((PresentationTimeStamp + Duration - TrimDurationAtEnd - EditStartMediaTime) / EditSpeedMultiplier) + EditStartTrackTime`

## See Also

### Inspecting Duration and Timing

- [`duration`](duration.md) — The total duration of a sample buffer.
- [`decodeTimeStamp`](decodetimestamp.md) — The decode timestamp of the first sample in the buffer.
- [`presentationTimeStamp`](presentationtimestamp.md) — The sample presentation timestamp that’s the earliest numerically in the sample buffer.
- [`outputDuration`](outputduration.md) — The output duration of the sample buffer.
- [`outputDecodeTimeStamp`](outputdecodetimestamp.md) — The output decode timestamp for a sample buffer.
- [`outputPresentationTimeStamp`](outputpresentationtimestamp.md) — The output presentation timestamp of a sample buffer.
- [`sampleTimingInfos()`](sampletiminginfos().md) — Retrieves an array of sample timing information structures that represents each sample in a sample buffer.
- [`sampleTimingInfo(at:)`](sampletiminginfo(at_)~109af3.md) — Returns sample timing information for a sample at the specified index.
- [`outputSampleTimingInfos()`](outputsampletiminginfos().md) — Retrieves an array of output sample timing information structures that represents each sample in a sample buffer.
