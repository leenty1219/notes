---
title: "preferredTransform"
path: /documentation/avfoundation/avplayervideooutput/configuration/preferredtransform
url: https://developer.apple.com/documentation/avfoundation/avplayervideooutput/configuration/preferredtransform
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# preferredTransform

*Instance Property*

The preferred transform of the visual media.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var preferredTransform: CGAffineTransform { get }
```

## Discussion

The system retrieves the transform from the [`AVAssetTrack`](../../avassettrack.md) that provides the media data. If the source track doesn’t specify a transform, the value of this property is [`CGAffineTransformIdentity`](../../../coregraphics/cgaffinetransformidentity.md).

## See Also

### Inspecting the configuration

- [`sourcePlayerItem`](sourceplayeritem.md) — The player item that’s the source of this configuration.
- [`dataChannelDescription`](datachanneldescription.md) — An array of data channels selected for this configuration.
- [`activationTime`](activationtime.md) — The host time this configuration became active on its associated player object.
