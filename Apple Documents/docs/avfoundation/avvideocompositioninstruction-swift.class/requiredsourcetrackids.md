---
title: "requiredSourceTrackIDs"
path: /documentation/avfoundation/avvideocompositioninstruction-swift.class/requiredsourcetrackids
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstruction-swift.class/requiredsourcetrackids
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# requiredSourceTrackIDs

*Instance Property*

The identifiers of source video tracks that the compositor requires to compose frames for the instruction.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var requiredSourceTrackIDs: [NSValue] { get }
```

## See Also

### Identifying source tracks

- [`requiredSourceSampleDataTrackIDs`](requiredsourcesampledatatrackids.md) — The identifiers of source sample data tracks that the compositor requires to compose frames for the instruction.
- [`passthroughTrackID`](passthroughtrackid.md) — The track identifier from an instruction source frame.
