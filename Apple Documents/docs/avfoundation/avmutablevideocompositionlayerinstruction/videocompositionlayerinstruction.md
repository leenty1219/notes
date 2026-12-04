---
title: "videoCompositionLayerInstruction"
path: /documentation/avfoundation/avmutablevideocompositionlayerinstruction/videocompositionlayerinstruction
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositionlayerinstruction/videocompositionlayerinstruction
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# videoCompositionLayerInstruction

*Type Method*

Returns a new mutable video composition layer instruction.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```occ
+ (instancetype) videoCompositionLayerInstruction;
```

## Return Value

A new mutable video composition layer instruction with no transform or opacity ramps and [`trackID`](trackid.md) initialized to [`kCMPersistentTrackID_Invalid`](../../coremedia/kcmpersistenttrackid_invalid.md).

## See Also

### Creating an instruction

- [`init(assetTrack:)`](init(assettrack_)~98dd38.md) — Creates a new mutable video composition layer instruction for the given track. *(deprecated)*
