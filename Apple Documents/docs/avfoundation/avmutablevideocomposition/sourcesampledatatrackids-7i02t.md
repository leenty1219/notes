---
title: "sourceSampleDataTrackIDs"
path: /documentation/avfoundation/avmutablevideocomposition/sourcesampledatatrackids-7i02t
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/sourcesampledatatrackids-7i02t
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# sourceSampleDataTrackIDs

*Instance Property*

The identifiers of source sample data tracks in the composition that the object requires to compose frames.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
@objc(_sourceSampleDataTrackIDs) override dynamic var sourceSampleDataTrackIDs: [CMPersistentTrackID] { get set }
```

## See Also

### Identifying source tracks

- [`sourceTrackIDForFrameTiming`](sourcetrackidforframetiming.md) — An identifier of the source track from which the video composition derives frame timing. *(deprecated)*
