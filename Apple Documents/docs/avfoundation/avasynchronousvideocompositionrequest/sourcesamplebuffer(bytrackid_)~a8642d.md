---
title: "sourceSampleBuffer(byTrackID:)"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/sourcesamplebuffer(bytrackid:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/sourcesamplebuffer(bytrackid:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 27.0), iPadOS 7.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.9+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# sourceSampleBuffer(byTrackID:)

*Instance Method*

Returns a source sample buffer for the track that contains the specified identifier.

**Availability:** iOS 7.0+ (deprecated 27.0), iPadOS 7.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.9+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func sourceSampleBuffer(byTrackID trackID: CMPersistentTrackID) -> CMSampleBuffer?
```

## Parameters

- `trackID`: The identifier of the track that contains the source sample data.

## Return Value

A sample buffer, or `nil` if not found.

## See Also

### Accessing source data

- [`attach(_:to:)`](attach(__to_)~1d38df.md) — Associates the pixel buffer with the specified spatial configuration.
- [`sourceFrame(byTrackID:)`](sourceframe(bytrackid_)~6ecab8.md) — Returns a source pixel buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceReadOnlyPixelBuffer(byTrackID:)`](sourcereadonlypixelbuffer(bytrackid_)~12cc34.md) — Returns the source CVReadOnlyPixelBuffer for the given track ID. If the track contains tagged buffers, a pixel buffer from one of the tagged buffers will be returned.
- [`sourceReadySampleBuffer(byTrackID:)`](sourcereadysamplebuffer(bytrackid_)~fffb4e.md) — Returns the source CMReadySampleBuffer for the given track ID.
- [`sourceSampleDataTrackIDs`](sourcesampledatatrackids-3yiab.md) — The identifiers of tracks that contain source sample data.
- [`sourceTaggedDynamicBuffers(byTrackID:)`](sourcetaggeddynamicbuffers(bytrackid_)~2ff14d.md) — Returns the source tagged dynamic buffers for the given track ID. Returns nil if the video track does not contain tagged buffers, or if the track does not contain video. This function should only be called when supportsSourceTaggedBuffer...
- [`sourceTimedMetadata(byTrackID:)`](sourcetimedmetadata(bytrackid_)~d28c22.md) — Returns a source timed metadata group for the track that contains the specified identifier.
- [`sourceTrackIDs`](sourcetrackids.md) — The identifiers of tracks that contain source video.
