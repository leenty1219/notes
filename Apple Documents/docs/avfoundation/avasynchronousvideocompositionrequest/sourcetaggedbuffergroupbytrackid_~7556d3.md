---
title: "sourceTaggedBufferGroupByTrackID:"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/sourcetaggedbuffergroupbytrackid:
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/sourcetaggedbuffergroupbytrackid:
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# sourceTaggedBufferGroupByTrackID:

*Instance Method*

Returns the source CMTaggedBufferGroupRef for the given track ID.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```occ
- (CMTaggedBufferGroupRef) sourceTaggedBufferGroupByTrackID:(CMPersistentTrackID) trackID;
```

## Parameters

- `trackID`: The track ID for the requested source tagged buffer group.

## Discussion

Returns nil if the video track does not contain tagged buffers. Returns nil if the track does not contain video. This function should only be called when supportsSourceTaggedBuffers is YES.

## See Also

### Accessing source data

- [`attachSpatialVideoConfiguration:toPixelBuffer:`](attachspatialvideoconfiguration_topixelbuffer_~1d0b50.md) — Associates the pixel buffer with the specified spatial configuration.
- [`sourceFrame(byTrackID:)`](sourceframe(bytrackid_)~6ecab8.md) — Returns a source pixel buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceSampleBuffer(byTrackID:)`](sourcesamplebuffer(bytrackid_)~a8642d.md) — Returns a source sample buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceSampleDataTrackIDs`](sourcesampledatatrackids-9vxz5.md) — The identifiers of tracks that contain source metadata.
- [`sourceTimedMetadata(byTrackID:)`](sourcetimedmetadata(bytrackid_)~d28c22.md) — Returns a source timed metadata group for the track that contains the specified identifier.
- [`sourceTrackIDs`](sourcetrackids.md) — The identifiers of tracks that contain source video.
