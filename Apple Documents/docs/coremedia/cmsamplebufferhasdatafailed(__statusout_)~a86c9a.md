---
title: "CMSampleBufferHasDataFailed(_:statusOut:)"
path: /documentation/coremedia/cmsamplebufferhasdatafailed(_:statusout:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebufferhasdatafailed(_:statusout:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferHasDataFailed(_:statusOut:)

*Function*

Returns a Boolean value that indicates whether the sample buffer’s data loading request failed.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferHasDataFailed(_ sbuf: CMSampleBuffer, statusOut: UnsafeMutablePointer<OSStatus>?) -> Bool
```

## Parameters

- `sbuf`: The `CMSampleBuffer` being interrogated.
- `statusOut`: Points to an `OSStatus` to receive a status code describing the failure. Pass `NULL` if you don’t want this information.

## See Also

### Determining Readiness

- [`CMSampleBufferDataIsReady(_:)`](cmsamplebufferdataisready(__)~826b9b.md) — Returns a Boolean value that indicates whether the sample buffer’s data is ready for use.
- [`CMSampleBufferSetDataReady(_:)`](cmsamplebuffersetdataready(__)~980357.md) — Marks a sample buffer’s data as ready for use.
- [`CMSampleBufferSetDataFailed(_:status:)`](cmsamplebuffersetdatafailed(__status_)~7d6678.md) — Marks the sample buffer’s data as failed to indicate that it won’t become ready.
- [`CMSampleBufferMakeDataReady(_:)`](cmsamplebuffermakedataready(__)~af3946.md) — Makes the sample buffer’s data ready for use by invoking its callback to load the data.
- [`CMSampleBufferTrackDataReadiness(_:sampleBufferToTrack:)`](cmsamplebuffertrackdatareadiness(__samplebuffertotrack_)~adc8d4.md) — Associates a sample buffer’s data readiness with that of another sample buffer.
