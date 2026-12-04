---
title: "CMSampleBufferGetNumSamples(_:)"
path: /documentation/coremedia/cmsamplebuffergetnumsamples(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffergetnumsamples(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferGetNumSamples(_:)

*Function*

Returns the number of media samples in a sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferGetNumSamples(_ sbuf: CMSampleBuffer) -> CMItemCount
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being interrogated.

## Return Value

The number of media samples in the `CMSampleBuffer`. 0 is returned if there is an error.

## See Also

### Inspecting Size Information

- [`CMSampleBufferGetTotalSampleSize(_:)`](cmsamplebuffergettotalsamplesize(__)~2c3c39.md) — Returns the total size in bytes of sample data in a sample buffer.
- [`CMSampleBufferGetSampleSize(_:at:)`](cmsamplebuffergetsamplesize(__at_)~95f34b.md) — Returns the size in bytes of a specified sample in a sample buffer.
- [`CMSampleBufferGetSampleSizeArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetsamplesizearray(__entrycount_arraytofill_entriesneededout_)~93d4af.md) — Retrieves an array of sample sizes that represents each sample in a sample buffer.
