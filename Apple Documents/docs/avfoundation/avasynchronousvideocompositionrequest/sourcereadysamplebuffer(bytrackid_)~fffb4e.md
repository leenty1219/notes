---
title: "sourceReadySampleBuffer(byTrackID:)"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/sourcereadysamplebuffer(bytrackid:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/sourcereadysamplebuffer(bytrackid:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# sourceReadySampleBuffer(byTrackID:)

*Instance Method*

Returns the source CMReadySampleBuffer for the given track ID.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func sourceReadySampleBuffer(byTrackID trackID: CMPersistentTrackID) -> CMReadySampleBuffer<CMSampleBuffer.DynamicContent>?
```

## Parameters

- `trackID`: The track ID for the requested source frame.

## Return Value

The source CMReadySampleBuffer for the given track ID.

## See Also

### Accessing source data

- [`attach(_:to:)`](attach(__to_)~1d38df.md) — Associates the pixel buffer with the specified spatial configuration.
- [`sourceFrame(byTrackID:)`](sourceframe(bytrackid_)~6ecab8.md) — Returns a source pixel buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceReadOnlyPixelBuffer(byTrackID:)`](sourcereadonlypixelbuffer(bytrackid_)~12cc34.md) — Returns the source CVReadOnlyPixelBuffer for the given track ID. If the track contains tagged buffers, a pixel buffer from one of the tagged buffers will be returned.
- [`sourceSampleBuffer(byTrackID:)`](sourcesamplebuffer(bytrackid_)~a8642d.md) — Returns a source sample buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceSampleDataTrackIDs`](sourcesampledatatrackids-3yiab.md) — The identifiers of tracks that contain source sample data.
- [`sourceTaggedDynamicBuffers(byTrackID:)`](sourcetaggeddynamicbuffers(bytrackid_)~2ff14d.md) — Returns the source tagged dynamic buffers for the given track ID. Returns nil if the video track does not contain tagged buffers, or if the track does not contain video. This function should only be called when supportsSourceTaggedBuffer...
- [`sourceTimedMetadata(byTrackID:)`](sourcetimedmetadata(bytrackid_)~d28c22.md) — Returns a source timed metadata group for the track that contains the specified identifier.
- [`sourceTrackIDs`](sourcetrackids.md) — The identifiers of tracks that contain source video.
