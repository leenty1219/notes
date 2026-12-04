---
title: "audioMixInputParameters"
path: /documentation/avfoundation/avmutableaudiomixinputparameters/audiomixinputparameters
url: https://developer.apple.com/documentation/avfoundation/avmutableaudiomixinputparameters/audiomixinputparameters
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# audioMixInputParameters

*Type Method*

Creates a mutable input parameters object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) audioMixInputParameters;
```

## Return Value

A mutable input parameters object with no volume ramps and [`trackID`](trackid.md) initialized to [`kCMPersistentTrackID_Invalid`](../../coremedia/kcmpersistenttrackid_invalid.md).

## See Also

### Creating input parameters

- [`init(track:)`](init(track_)~e047c9.md) — Creates a mutable input parameters object for a given track.
