---
title: "sourceSampleDataTrackIDs"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/sourcesampledatatrackids-3yiab
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/sourcesampledatatrackids-3yiab
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# sourceSampleDataTrackIDs

*Instance Property*

The identifiers of tracks that contain source sample data.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
@nonobjc var sourceSampleDataTrackIDs: [CMPersistentTrackID] { get }
```

## Discussion

Sample data tracks have a media type of [`kCMMediaType_Metadata`](../../coremedia/kcmmediatype_metadata.md).

## See Also

### Accessing source data

- [`attach(_:to:)`](attach(__to_)~1d38df.md) — Associates the pixel buffer with the specified spatial configuration.
- [`sourceFrame(byTrackID:)`](sourceframe(bytrackid_)~6ecab8.md) — Returns a source pixel buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceReadOnlyPixelBuffer(byTrackID:)`](sourcereadonlypixelbuffer(bytrackid_)~12cc34.md) — Returns the source CVReadOnlyPixelBuffer for the given track ID. If the track contains tagged buffers, a pixel buffer from one of the tagged buffers will be returned.
- [`sourceReadySampleBuffer(byTrackID:)`](sourcereadysamplebuffer(bytrackid_)~fffb4e.md) — Returns the source CMReadySampleBuffer for the given track ID.
- [`sourceSampleBuffer(byTrackID:)`](sourcesamplebuffer(bytrackid_)~a8642d.md) — Returns a source sample buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceTaggedDynamicBuffers(byTrackID:)`](sourcetaggeddynamicbuffers(bytrackid_)~2ff14d.md) — Returns the source tagged dynamic buffers for the given track ID. Returns nil if the video track does not contain tagged buffers, or if the track does not contain video. This function should only be called when supportsSourceTaggedBuffer...
- [`sourceTimedMetadata(byTrackID:)`](sourcetimedmetadata(bytrackid_)~d28c22.md) — Returns a source timed metadata group for the track that contains the specified identifier.
- [`sourceTrackIDs`](sourcetrackids.md) — The identifiers of tracks that contain source video.
