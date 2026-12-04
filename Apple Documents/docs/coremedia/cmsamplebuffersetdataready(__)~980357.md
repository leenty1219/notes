---
title: "CMSampleBufferSetDataReady(_:)"
path: /documentation/coremedia/cmsamplebuffersetdataready(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffersetdataready(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSampleBufferSetDataReady(_:)

*Function*

Marks a sample buffer’s data as ready for use.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSampleBufferSetDataReady(_ sbuf: CMSampleBuffer) -> OSStatus
```

## Parameters

- `sbuf`: The sample buffer being modified.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

There’s no way to undo this operation. The only way to get an “unready” `CMSampleBuffer` is to call `CMSampleBufferCreate` with the `dataReady` parameter set to `false`.

## See Also

### Determining Readiness

- [`CMSampleBufferDataIsReady(_:)`](cmsamplebufferdataisready(__)~826b9b.md) — Returns a Boolean value that indicates whether the sample buffer’s data is ready for use.
- [`CMSampleBufferSetDataFailed(_:status:)`](cmsamplebuffersetdatafailed(__status_)~7d6678.md) — Marks the sample buffer’s data as failed to indicate that it won’t become ready.
- [`CMSampleBufferHasDataFailed(_:statusOut:)`](cmsamplebufferhasdatafailed(__statusout_)~a86c9a.md) — Returns a Boolean value that indicates whether the sample buffer’s data loading request failed.
- [`CMSampleBufferMakeDataReady(_:)`](cmsamplebuffermakedataready(__)~af3946.md) — Makes the sample buffer’s data ready for use by invoking its callback to load the data.
- [`CMSampleBufferTrackDataReadiness(_:sampleBufferToTrack:)`](cmsamplebuffertrackdatareadiness(__samplebuffertotrack_)~adc8d4.md) — Associates a sample buffer’s data readiness with that of another sample buffer.
