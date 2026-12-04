---
title: "preferredTransform"
path: /documentation/avfoundation/avmutablemovie/preferredtransform
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/preferredtransform
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# preferredTransform

*Instance Property*

The asset’s transform preference to apply to its visual content during presentation or processing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
var preferredTransform: CGAffineTransform { get set }
```

## Discussion

The value is typically, but not always, the identity transform.

## See Also

### Inspecting preferences

- [`preferredRate`](preferredrate.md) — The asset’s rate preference for playing its media.
- [`preferredVolume`](preferredvolume.md) — The asset’s volume preference for playing its audible media.
- [`preferredMediaSelection`](preferredmediaselection.md) — The default media selections for this asset’s media selection groups.
