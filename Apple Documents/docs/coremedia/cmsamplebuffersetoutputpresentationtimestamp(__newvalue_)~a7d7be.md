---
title: "CMSampleBufferSetOutputPresentationTimeStamp(_:newValue:)"
path: /documentation/coremedia/cmsamplebuffersetoutputpresentationtimestamp(_:newvalue:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffersetoutputpresentationtimestamp(_:newvalue:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferSetOutputPresentationTimeStamp(_:newValue:)

*Function*

Sets an output presentation timestamp to use in place of a calculated value.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferSetOutputPresentationTimeStamp(_ sbuf: CMSampleBuffer, newValue outputPresentationTimeStamp: CMTime) -> OSStatus
```

## Parameters

- `sbuf`: The sample buffer being interrogated
- `outputPresentationTimeStamp`: New value for `OutputPresentationTimeStamp`. Pass `kCMTimeInvalid` to go back to the default calculation.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

The output presentation timestamp is the time at which the decoded, trimmed, stretched and possibly reversed samples should commence being presented. By default, this is calculated by calling `CMSampleBufferGetOutputPresentationTimeStamp`. Call `CMSampleBufferSetOutputPresentationTimeStamp` to explicitly set the value for `CMSampleBufferGetOutputPresentationTimeStamp` to return.

For general forward playback in a scaled edit, the OutputPresentationTimeStamp should be set to:

`((PresentationTimeStamp + TrimDurationAtStart - EditStartMediaTime) / EditSpeedMultiplier) + EditStartTrackTime.`

For general reversed playback `OutputPresentationTimeStamp` should be set to:

`((PresentationTimeStamp + Duration - TrimDurationAtEnd - EditStartMediaTime) / EditSpeedMultiplier) + EditStartTrackTime`.

## See Also

### Inspecting Duration and Timing

- [`CMSampleBufferGetDuration(_:)`](cmsamplebuffergetduration(__)~25f589.md) — Returns the total duration of a sample buffer.
- [`CMSampleBufferGetDecodeTimeStamp(_:)`](cmsamplebuffergetdecodetimestamp(__)~b30e73.md) — Returns the decode timestamp that’s the earliest numerically of all the samples in a sample buffer.
- [`CMSampleBufferGetPresentationTimeStamp(_:)`](cmsamplebuffergetpresentationtimestamp(__)~1d448d.md) — Returns the presentation timestamp that’s the earliest numerically of all the samples in a sample buffer.
- [`CMSampleBufferGetOutputDuration(_:)`](cmsamplebuffergetoutputduration(__)~77ee69.md) — Returns the output duration of a sample buffer.
- [`CMSampleBufferGetOutputDecodeTimeStamp(_:)`](cmsamplebuffergetoutputdecodetimestamp(__)~044801.md) — Returns the output decode timestamp of a sample buffer.
- [`CMSampleBufferGetOutputPresentationTimeStamp(_:)`](cmsamplebuffergetoutputpresentationtimestamp(__)~e31d22.md) — Returns the output presentation timestamp of a sample buffer.
- [`CMSampleBufferGetSampleTimingInfo(_:at:timingInfoOut:)`](cmsamplebuffergetsampletiminginfo(__at_timinginfoout_)~c538cd.md) — Retrieves a timing information structure that describes a specified sample in a sample buffer.
- [`CMSampleBufferGetSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetsampletiminginfoarray(__entrycount_arraytofill_entriesneededout_)~f6dbcb.md) — Retrieves an array of sample timing information structures that represents each sample in a sample buffer.
- [`CMSampleBufferGetOutputSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetoutputsampletiminginfoarray(__entrycount_arraytofill_entriesneededout_)~fedf9f.md) — Retrieves an array of output timing information structures that represents each sample in a sample buffer.
