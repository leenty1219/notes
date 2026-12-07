---
title: "sourcePlayerItem"
path: /documentation/avfoundation/avplayervideooutput/configuration/sourceplayeritem
url: https://developer.apple.com/documentation/avfoundation/avplayervideooutput/configuration/sourceplayeritem
kind: property
module: AVFoundation
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+"
---

# sourcePlayerItem

*Instance Property*

The player item that’s the source of this configuration.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+

```swift
weak var sourcePlayerItem: AVPlayerItem? { get }
```

## See Also

### Inspecting the configuration

- [`dataChannelDescription`](datachanneldescription.md) — An array of data channels selected for this configuration.
- [`activationTime`](activationtime.md) — The host time this configuration became active on its associated player object.
- [`preferredTransform`](preferredtransform.md) — The preferred transform of the visual media.
