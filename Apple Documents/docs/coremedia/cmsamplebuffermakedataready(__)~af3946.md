---
title: "CMSampleBufferMakeDataReady(_:)"
path: /documentation/coremedia/cmsamplebuffermakedataready(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffermakedataready(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferMakeDataReady(_:)

*Function*

Makes the sample buffer’s data ready for use by invoking its callback to load the data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferMakeDataReady(_ sbuf: CMSampleBuffer) -> OSStatus
```

## Parameters

- `sbuf`: The sample buffer being modified.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

The `CMSampleBufferMakeDataReadyCallback` is passed in by the client during creation. It must return 0 if successful, and in that case, `CMSampleBufferMakeDataReady` sets the data readiness of the `CMSampleBuffer` to true. If the sample buffer isn’t ready, and there’s no `CMSampleBufferMakeDataReadyCallback` to call, `kCMSampleBufferError_BufferNotReady` will be returned. Similarly, if the `CMSampleBuffer` isn’t ready, and the `CMSampleBufferMakeDataReadyCallback` fails and returns an error, [`CMSampleBuffer`](cmsamplebuffer.md) will be returned.

## See Also

### Determining Readiness

- [`CMSampleBufferDataIsReady(_:)`](cmsamplebufferdataisready(__)~826b9b.md) — Returns a Boolean value that indicates whether the sample buffer’s data is ready for use.
- [`CMSampleBufferSetDataReady(_:)`](cmsamplebuffersetdataready(__)~980357.md) — Marks a sample buffer’s data as ready for use.
- [`CMSampleBufferSetDataFailed(_:status:)`](cmsamplebuffersetdatafailed(__status_)~7d6678.md) — Marks the sample buffer’s data as failed to indicate that it won’t become ready.
- [`CMSampleBufferHasDataFailed(_:statusOut:)`](cmsamplebufferhasdatafailed(__statusout_)~a86c9a.md) — Returns a Boolean value that indicates whether the sample buffer’s data loading request failed.
- [`CMSampleBufferTrackDataReadiness(_:sampleBufferToTrack:)`](cmsamplebuffertrackdatareadiness(__samplebuffertotrack_)~adc8d4.md) — Associates a sample buffer’s data readiness with that of another sample buffer.
