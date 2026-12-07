---
title: "preferredVolume"
path: /documentation/avfoundation/avmutablemovie/preferredvolume
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/preferredvolume
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# preferredVolume

*Instance Property*

The asset’s volume preference for playing its audible media.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var preferredVolume: Float { get set }
```

## Discussion

This value is typically, but not always, 1.0.

## See Also

### Inspecting preferences

- [`preferredRate`](preferredrate.md) — The asset’s rate preference for playing its media.
- [`preferredTransform`](preferredtransform.md) — The asset’s transform preference to apply to its visual content during presentation or processing.
- [`preferredMediaSelection`](preferredmediaselection.md) — The default media selections for this asset’s media selection groups.
