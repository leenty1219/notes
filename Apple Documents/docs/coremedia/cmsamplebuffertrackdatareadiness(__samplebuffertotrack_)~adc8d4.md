---
title: "CMSampleBufferTrackDataReadiness(_:sampleBufferToTrack:)"
path: /documentation/coremedia/cmsamplebuffertrackdatareadiness(_:samplebuffertotrack:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffertrackdatareadiness(_:samplebuffertotrack:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferTrackDataReadiness(_:sampleBufferToTrack:)

*Function*

Associates a sample buffer’s data readiness with that of another sample buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferTrackDataReadiness(_ sbuf: CMSampleBuffer, sampleBufferToTrack: CMSampleBuffer) -> OSStatus
```

## Parameters

- `sbuf`: The sample buffer being modified.
- `sampleBufferToTrack`: The sample buffer being tracked.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

After calling this API, if `CMSampleBufferDataIsReady` is called, it will return `sampleBufferToTrack`’s data readiness. If `CMSampleBufferMakeDataReady` is called, it will make `sampleBufferToTrack` data ready.

Example of use: This allows bursting a multi-sample `CMSampleBuffer` into single-sample `CMSampleBuffers` before the data is ready. The single-sample `CMSampleBuffers` will all track the multi-sample `CMSampleBuffer’s` data readiness.

## See Also

### Determining Readiness

- [`CMSampleBufferDataIsReady(_:)`](cmsamplebufferdataisready(__)~826b9b.md) — Returns a Boolean value that indicates whether the sample buffer’s data is ready for use.
- [`CMSampleBufferSetDataReady(_:)`](cmsamplebuffersetdataready(__)~980357.md) — Marks a sample buffer’s data as ready for use.
- [`CMSampleBufferSetDataFailed(_:status:)`](cmsamplebuffersetdatafailed(__status_)~7d6678.md) — Marks the sample buffer’s data as failed to indicate that it won’t become ready.
- [`CMSampleBufferHasDataFailed(_:statusOut:)`](cmsamplebufferhasdatafailed(__statusout_)~a86c9a.md) — Returns a Boolean value that indicates whether the sample buffer’s data loading request failed.
- [`CMSampleBufferMakeDataReady(_:)`](cmsamplebuffermakedataready(__)~af3946.md) — Makes the sample buffer’s data ready for use by invoking its callback to load the data.
