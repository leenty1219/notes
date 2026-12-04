---
title: "dataChannelDescription"
path: /documentation/avfoundation/avplayervideooutput/configuration/datachanneldescription
url: https://developer.apple.com/documentation/avfoundation/avplayervideooutput/configuration/datachanneldescription
kind: property
module: AVFoundation
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+"
---

# dataChannelDescription

*Instance Property*

An array of data channels selected for this configuration.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+, visionOS 1.1+, watchOS 10.2+

```swift
var dataChannelDescription: [[CMTag]] { get }
```

## See Also

### Inspecting the configuration

- [`sourcePlayerItem`](sourceplayeritem.md) — The player item that’s the source of this configuration.
- [`activationTime`](activationtime.md) — The host time this configuration became active on its associated player object.
- [`preferredTransform`](preferredtransform.md) — The preferred transform of the visual media.
