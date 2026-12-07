---
title: "attach(_:to:)"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/attach(_:to:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/attach(_:to:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# attach(_:to:)

*Instance Method*

Associates the pixel buffer with the specified spatial configuration.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func attach(_ spatialVideoConfiguration: AVSpatialVideoConfiguration, to pixelBuffer: inout CVMutablePixelBuffer) throws
```

## Parameters

- `spatialVideoConfiguration`: The spatial configuration to associate with the pixel buffer.
- `pixelBuffer`: The pixel buffer to associate with the spatial configuration. NOTE: The spatial configuration must be one of the spatial configurations specified in the AVVideoComposition’s spatialConfigurations property. An exception will be thrown otherwise. NOTE: All pixel buffers from the custom compositor must be associated with the same spatial configuration. An exception will be thrown otherwise. Specify a value of .nonSpatial for spatialVideoConfiguration to indicate the video is not spatial, but note that a .nonSpatial configuration must be in the `AVVideoComposition/spatialConfigurations` property or an exception will be thrown.

## See Also

### Accessing source data

- [`sourceFrame(byTrackID:)`](sourceframe(bytrackid_)~6ecab8.md) — Returns a source pixel buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceReadOnlyPixelBuffer(byTrackID:)`](sourcereadonlypixelbuffer(bytrackid_)~12cc34.md) — Returns the source CVReadOnlyPixelBuffer for the given track ID. If the track contains tagged buffers, a pixel buffer from one of the tagged buffers will be returned.
- [`sourceReadySampleBuffer(byTrackID:)`](sourcereadysamplebuffer(bytrackid_)~fffb4e.md) — Returns the source CMReadySampleBuffer for the given track ID.
- [`sourceSampleBuffer(byTrackID:)`](sourcesamplebuffer(bytrackid_)~a8642d.md) — Returns a source sample buffer for the track that contains the specified identifier. *(deprecated)*
- [`sourceSampleDataTrackIDs`](sourcesampledatatrackids-3yiab.md) — The identifiers of tracks that contain source sample data.
- [`sourceTaggedDynamicBuffers(byTrackID:)`](sourcetaggeddynamicbuffers(bytrackid_)~2ff14d.md) — Returns the source tagged dynamic buffers for the given track ID. Returns nil if the video track does not contain tagged buffers, or if the track does not contain video. This function should only be called when supportsSourceTaggedBuffer...
- [`sourceTimedMetadata(byTrackID:)`](sourcetimedmetadata(bytrackid_)~d28c22.md) — Returns a source timed metadata group for the track that contains the specified identifier.
- [`sourceTrackIDs`](sourcetrackids.md) — The identifiers of tracks that contain source video.
