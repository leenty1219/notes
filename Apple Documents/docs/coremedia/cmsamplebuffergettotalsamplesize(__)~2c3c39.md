---
title: "CMSampleBufferGetTotalSampleSize(_:)"
path: /documentation/coremedia/cmsamplebuffergettotalsamplesize(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffergettotalsamplesize(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferGetTotalSampleSize(_:)

*Function*

Returns the total size in bytes of sample data in a sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferGetTotalSampleSize(_ sbuf: CMSampleBuffer) -> Int
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being interrogated.

## Return Value

Total size in bytes of sample data in the `CMSampleBuffer`. If there are no sample sizes in this `CMSampleBuffer`, a size of 0 will be returned.

## See Also

### Inspecting Size Information

- [`CMSampleBufferGetNumSamples(_:)`](cmsamplebuffergetnumsamples(__)~f1187b.md) — Returns the number of media samples in a sample buffer.
- [`CMSampleBufferGetSampleSize(_:at:)`](cmsamplebuffergetsamplesize(__at_)~95f34b.md) — Returns the size in bytes of a specified sample in a sample buffer.
- [`CMSampleBufferGetSampleSizeArray(_:entryCount:arrayToFill:entriesNeededOut:)`](cmsamplebuffergetsamplesizearray(__entrycount_arraytofill_entriesneededout_)~93d4af.md) — Retrieves an array of sample sizes that represents each sample in a sample buffer.
