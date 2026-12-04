---
title: "CMSampleBufferSetDataFailed(_:status:)"
path: /documentation/coremedia/cmsamplebuffersetdatafailed(_:status:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffersetdatafailed(_:status:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferSetDataFailed(_:status:)

*Function*

Marks the sample buffer’s data as failed to indicate that it won’t become ready.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferSetDataFailed(_ sbuf: CMSampleBuffer, status: OSStatus) -> OSStatus
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being modified.
- `status`: A status describing the failure.

## See Also

### Determining Readiness

- [`CMSampleBufferDataIsReady(_:)`](cmsamplebufferdataisready(__)~826b9b.md) — Returns a Boolean value that indicates whether the sample buffer’s data is ready for use.
- [`CMSampleBufferSetDataReady(_:)`](cmsamplebuffersetdataready(__)~980357.md) — Marks a sample buffer’s data as ready for use.
- [`CMSampleBufferHasDataFailed(_:statusOut:)`](cmsamplebufferhasdatafailed(__statusout_)~a86c9a.md) — Returns a Boolean value that indicates whether the sample buffer’s data loading request failed.
- [`CMSampleBufferMakeDataReady(_:)`](cmsamplebuffermakedataready(__)~af3946.md) — Makes the sample buffer’s data ready for use by invoking its callback to load the data.
- [`CMSampleBufferTrackDataReadiness(_:sampleBufferToTrack:)`](cmsamplebuffertrackdatareadiness(__samplebuffertotrack_)~adc8d4.md) — Associates a sample buffer’s data readiness with that of another sample buffer.
