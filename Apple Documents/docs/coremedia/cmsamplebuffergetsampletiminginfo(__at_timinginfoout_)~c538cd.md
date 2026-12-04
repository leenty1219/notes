---
title: "CMSampleBufferGetSampleTimingInfo(_:at:timingInfoOut:)"
path: /documentation/coremedia/cmsamplebuffergetsampletiminginfo(_:at:timinginfoout:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffergetsampletiminginfo(_:at:timinginfoout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferGetSampleTimingInfo(_:at:timingInfoOut:)

*Function*

Retrieves a timing information structure that describes a specified sample in a sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferGetSampleTimingInfo(_ sbuf: CMSampleBuffer, at sampleIndex: CMItemIndex, timingInfoOut: UnsafeMutablePointer<CMSampleTimingInfo>) -> OSStatus
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being interrogated.
- `sampleIndex`: Sample index (0 is the first sample in `sbuf`).
- `timingInfoOut`: On output, points to a single `CMSampleTimingInfo` struct to receive the timing info.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

A sample-specific [`CMSampleTimingInfo`](cmsampletiminginfo.md) struct will be returned with a sample-specific `presentationTimeStamp` and `decodeTimeStamp`, even if a single `CMSampleTimingInfo` struct was used during creation to describe all the samples in the buffer. The timing info struct must be allocated by the caller. If the sample index isn’t in the range 0…numSamples-1, [`CMSampleBuffer`](cmsamplebuffer.md) will be returned. If there’s no `timingInfo` in this `CMSampleBuffer`, [`CMSampleBuffer`](cmsamplebuffer.md) will be returned.

## See Also

### Inspecting Duration and Timing

- [`CMSampleBufferGetDuration(_:)`](cmsamplebuffergetduration(__)~25f589.md) — Returns the total duration of a sample buffer.
- [`CMSampleBufferGetDecodeTimeStamp(_:)`](cmsamplebuffergetdecodetimestamp(__)~b30e73.md) — Returns the decode timestamp that’s the earliest numerically of all the samples in a sample buffer.
- [`CMSampleBufferGetPresentationTimeStamp(_:)`](cmsamplebuffergetpresentationtimestamp(__)~1d448d.md) — Returns the presentation timestamp that’s the earliest numerically of all the samples in a sample buffer.
- [`CMSampleBufferGetOutputDuration(_:)`](cmsamplebuffergetoutputduration(__)~77ee69.md) — Returns the output duration of a sample buffer.
- [`CMSampleBufferGetOutputDecodeTimeStamp(_:)`](cmsamplebuffergetoutputdecodetimestamp(__)~044801.md) — Returns the output decode timestamp of a sample buffer.
- [`CMSampleBufferGetOutputPresentationTimeStamp(_:)`](cmsamplebuffergetoutputpresentationtimestamp(__)~e31d22.md) — Returns the output presentation timestamp of a sample buffer.
- [`CMSampleBufferSetOutputPresentationTimeStamp(_:newValue:)`](cmsamplebuffersetoutputpresentationtimestamp(__newvalue_)~a7d7be.md) — Sets an output presentation timestamp to use in place of a calculated value.
- [`CMSampleBufferGetSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetsampletiminginfoarray(__entrycount_arraytofill_entriesneededout_)~f6dbcb.md) — Retrieves an array of sample timing information structures that represents each sample in a sample buffer.
- [`CMSampleBufferGetOutputSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetoutputsampletiminginfoarray(__entrycount_arraytofill_entriesneededout_)~fedf9f.md) — Retrieves an array of output timing information structures that represents each sample in a sample buffer.
