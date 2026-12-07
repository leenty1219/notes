---
title: "activationTime"
path: /documentation/avfoundation/avplayervideooutput/configuration/activationtime
url: https://developer.apple.com/documentation/avfoundation/avplayervideooutput/configuration/activationtime
kind: property
module: AVFoundation
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+"
---

# activationTime

*Instance Property*

The host time this configuration became active on its associated player object.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+

```swift
var activationTime: CMTime { get }
```

## See Also

### Inspecting the configuration

- [`sourcePlayerItem`](sourceplayeritem.md) — The player item that’s the source of this configuration.
- [`dataChannelDescription`](datachanneldescription.md) — An array of data channels selected for this configuration.
- [`preferredTransform`](preferredtransform.md) — The preferred transform of the visual media.
