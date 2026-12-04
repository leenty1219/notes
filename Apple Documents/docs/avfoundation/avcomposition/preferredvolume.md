---
title: "preferredVolume"
path: /documentation/avfoundation/avcomposition/preferredvolume
url: https://developer.apple.com/documentation/avfoundation/avcomposition/preferredvolume
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# preferredVolume

*Instance Property*

The asset’s volume preference for playing its audible media.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var preferredVolume: Float { get }
```

## Discussion

This value is typically, but not always, 1.0.

## See Also

### Inspecting preferences

- [`preferredRate`](preferredrate.md) — The asset’s rate preference for playing its media.
- [`preferredTransform`](preferredtransform.md) — The asset’s transform preference to apply to its visual content during presentation or processing.
- [`preferredMediaSelection`](preferredmediaselection.md) — The default media selections for this asset’s media selection groups.
- [`preferredDisplayCriteria`](preferreddisplaycriteria.md) — The asset’s display mode preference for optimal playback of its content.
