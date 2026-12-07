---
title: "CMSampleBufferGetDecodeTimeStamp(_:)"
path: /documentation/coremedia/cmsamplebuffergetdecodetimestamp(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffergetdecodetimestamp(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferGetDecodeTimeStamp(_:)

*Function*

Returns the decode timestamp that’s the earliest numerically of all the samples in a sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferGetDecodeTimeStamp(_ sbuf: CMSampleBuffer) -> CMTime
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being interrogated.

## Return Value

The numerically earliest sample decode timestamp in the `CMSampleBuffer` or `kCMTimeInvalid` if there is an error.

## Discussion

The returned decode timestamp is always the decode timestamp of the first sample in the buffer, because even out-of-presentation-order samples are expected to be in decode order in the buffer.

## See Also

### Inspecting Duration and Timing

- [`CMSampleBufferGetDuration(_:)`](cmsamplebuffergetduration(__)~25f589.md) — Returns the total duration of a sample buffer.
- [`CMSampleBufferGetPresentationTimeStamp(_:)`](cmsamplebuffergetpresentationtimestamp(__)~1d448d.md) — Returns the presentation timestamp that’s the earliest numerically of all the samples in a sample buffer.
- [`CMSampleBufferGetOutputDuration(_:)`](cmsamplebuffergetoutputduration(__)~77ee69.md) — Returns the output duration of a sample buffer.
- [`CMSampleBufferGetOutputDecodeTimeStamp(_:)`](cmsamplebuffergetoutputdecodetimestamp(__)~044801.md) — Returns the output decode timestamp of a sample buffer.
- [`CMSampleBufferGetOutputPresentationTimeStamp(_:)`](cmsamplebuffergetoutputpresentationtimestamp(__)~e31d22.md) — Returns the output presentation timestamp of a sample buffer.
- [`CMSampleBufferSetOutputPresentationTimeStamp(_:newValue:)`](cmsamplebuffersetoutputpresentationtimestamp(__newvalue_)~a7d7be.md) — Sets an output presentation timestamp to use in place of a calculated value.
- [`CMSampleBufferGetSampleTimingInfo(_:at:timingInfoOut:)`](cmsamplebuffergetsampletiminginfo(__at_timinginfoout_)~c538cd.md) — Retrieves a timing information structure that describes a specified sample in a sample buffer.
- [`CMSampleBufferGetSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetsampletiminginfoarray(__entrycount_arraytofill_entriesneededout_)~f6dbcb.md) — Retrieves an array of sample timing information structures that represents each sample in a sample buffer.
- [`CMSampleBufferGetOutputSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetoutputsampletiminginfoarray(__entrycount_arraytofill_entriesneededout_)~fedf9f.md) — Retrieves an array of output timing information structures that represents each sample in a sample buffer.
