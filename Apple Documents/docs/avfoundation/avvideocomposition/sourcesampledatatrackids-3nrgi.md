---
title: "sourceSampleDataTrackIDs"
path: /documentation/avfoundation/avvideocomposition/sourcesampledatatrackids-3nrgi
url: https://developer.apple.com/documentation/avfoundation/avvideocomposition/sourcesampledatatrackids-3nrgi
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# sourceSampleDataTrackIDs

*Instance Property*

The identifiers of source sample data tracks in the composition that the compositor requires to compose frames.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```occ
@property (nonatomic, readonly) NSArray<NSNumber *> * sourceSampleDataTrackIDs;
```

## See Also

### Identifying source tracks

- [`sourceTrackIDForFrameTiming`](sourcetrackidforframetiming.md) — An identifier of the source track from which the video composition derives frame timing.
