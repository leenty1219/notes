---
title: "CMSampleBufferGetOutputSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)"
path: /documentation/coremedia/cmsamplebuffergetoutputsampletiminginfoarray(_:entrycount:arraytofill:entriesneededout:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffergetoutputsampletiminginfoarray(_:entrycount:arraytofill:entriesneededout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferGetOutputSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)

*Function*

Retrieves an array of output timing information structures that represents each sample in a sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferGetOutputSampleTimingInfoArray(_ sbuf: CMSampleBuffer, entryCount timingArrayEntries: CMItemCount, arrayToFill timingArrayOut: UnsafeMutablePointer<CMSampleTimingInfo>?, entriesNeededOut timingArrayEntriesNeededOut: UnsafeMutablePointer<CMItemCount>?) -> OSStatus
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being interrogated.
- `timingArrayEntries`: Number of entries in timing array.
- `timingArrayOut`: On output, points to an array of `CMSampleTimingInfo` structs to receive the timing info.
- `timingArrayEntriesNeededOut`: Number of entries needed for the result.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

If only one [`CMSampleTimingInfo`](cmsampletiminginfo.md) struct is returned, it applies to all samples in the buffer.See documentation of [`CMSampleTimingInfo`](cmsampletiminginfo.md) for details of how a single `CMSampleTimingInfo` struct can apply to multiple samples. The `timingArrayOut` must be allocated by the caller, and the number of entries allocated must be passed in `timingArrayEntries`. If `timingArrayOut` is `NULL`, `timingArrayEntriesNeededOut` will return the required number of entries. Similarly, if `*timingArrayEntriesNeededOut` is too small, [`CMSampleBuffer`](cmsamplebuffer.md) will be returned, and `timingArrayEntriesNeededOut` will return the required number of entries. In either case, the caller can then make an appropriately-sized `timingArrayOut` and call again. For example, the caller might pass the address of a `CMSampleTimingInfo` struct on the stack (as timingArrayOut), and 1 as `timingArrayEntries`. If all samples are describable with a single `CMSampleTimingInfo` struct (or there’s only one sample in the `CMSampleBuffer`), this call will succeed. If not, it will fail, and will return the number of entries required in `timingArrayEntriesNeededOut`. Only in this case will the caller actually need to allocate an array. If there’s no timingInfo in this `CMSampleBuffer`, [`CMSampleBuffer`](cmsamplebuffer.md) will be returned, and `*timingArrayEntriesNeededOut` will be set to 0.

## See Also

### Inspecting Duration and Timing

- [`CMSampleBufferGetDuration(_:)`](cmsamplebuffergetduration(__)~25f589.md) — Returns the total duration of a sample buffer.
- [`CMSampleBufferGetDecodeTimeStamp(_:)`](cmsamplebuffergetdecodetimestamp(__)~b30e73.md) — Returns the decode timestamp that’s the earliest numerically of all the samples in a sample buffer.
- [`CMSampleBufferGetPresentationTimeStamp(_:)`](cmsamplebuffergetpresentationtimestamp(__)~1d448d.md) — Returns the presentation timestamp that’s the earliest numerically of all the samples in a sample buffer.
- [`CMSampleBufferGetOutputDuration(_:)`](cmsamplebuffergetoutputduration(__)~77ee69.md) — Returns the output duration of a sample buffer.
- [`CMSampleBufferGetOutputDecodeTimeStamp(_:)`](cmsamplebuffergetoutputdecodetimestamp(__)~044801.md) — Returns the output decode timestamp of a sample buffer.
- [`CMSampleBufferGetOutputPresentationTimeStamp(_:)`](cmsamplebuffergetoutputpresentationtimestamp(__)~e31d22.md) — Returns the output presentation timestamp of a sample buffer.
- [`CMSampleBufferSetOutputPresentationTimeStamp(_:newValue:)`](cmsamplebuffersetoutputpresentationtimestamp(__newvalue_)~a7d7be.md) — Sets an output presentation timestamp to use in place of a calculated value.
- [`CMSampleBufferGetSampleTimingInfo(_:at:timingInfoOut:)`](cmsamplebuffergetsampletiminginfo(__at_timinginfoout_)~c538cd.md) — Retrieves a timing information structure that describes a specified sample in a sample buffer.
- [`CMSampleBufferGetSampleTimingInfoArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetsampletiminginfoarray(__entrycount_arraytofill_entriesneededout_)~f6dbcb.md) — Retrieves an array of sample timing information structures that represents each sample in a sample buffer.
