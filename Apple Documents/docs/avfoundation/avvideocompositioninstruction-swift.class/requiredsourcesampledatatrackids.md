---
title: "requiredSourceSampleDataTrackIDs"
path: /documentation/avfoundation/avvideocompositioninstruction-swift.class/requiredsourcesampledatatrackids
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstruction-swift.class/requiredsourcesampledatatrackids
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# requiredSourceSampleDataTrackIDs

*Instance Property*

The identifiers of source sample data tracks that the compositor requires to compose frames for the instruction.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
var requiredSourceSampleDataTrackIDs: [NSNumber] { get }
```

## See Also

### Identifying source tracks

- [`requiredSourceTrackIDs`](requiredsourcetrackids.md) — The identifiers of source video tracks that the compositor requires to compose frames for the instruction.
- [`passthroughTrackID`](passthroughtrackid.md) — The track identifier from an instruction source frame.
