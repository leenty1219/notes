---
title: "sourceSampleDataTrackIDs"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/sourcesampledatatrackids-9vxz5
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/sourcesampledatatrackids-9vxz5
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# sourceSampleDataTrackIDs

*Instance Property*

The identifiers of tracks that contain source metadata.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```occ
@property (nonatomic, readonly) NSArray<NSNumber *> * sourceSampleDataTrackIDs;
```

## Discussion

The track identifiers are of type [`kCMMediaType_Metadata`](../../coremedia/kcmmediatype_metadata.md).

## See Also

### Accessing source data

- [`attachSpatialVideoConfiguration:toPixelBuffer:`](attachspatialvideoconfiguration_topixelbuffer_~1d0b50.md) — Associates the pixel buffer with the specified spatial configuration.
- [`sourceFrame(byTrackID:)`](sourceframe(bytrackid_)~6ecab8.md) — Returns a source pixel buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceSampleBuffer(byTrackID:)`](sourcesamplebuffer(bytrackid_)~a8642d.md) — Returns a source sample buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceTaggedBufferGroupByTrackID:`](sourcetaggedbuffergroupbytrackid_~7556d3.md) — Returns the source CMTaggedBufferGroupRef for the given track ID.
- [`sourceTimedMetadata(byTrackID:)`](sourcetimedmetadata(bytrackid_)~d28c22.md) — Returns a source timed metadata group for the track that contains the specified identifier.
- [`sourceTrackIDs`](sourcetrackids.md) — The identifiers of tracks that contain source video.
