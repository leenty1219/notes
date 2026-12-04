---
title: "isEnabled"
path: /documentation/avkit/avcaptureeventinteraction/isenabled
url: https://developer.apple.com/documentation/avkit/avcaptureeventinteraction/isenabled
kind: property
module: AVKit
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+"
---

# isEnabled

*Instance Property*

A Boolean value that indicates whether this capture event interaction is in an enabled state.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+

```swift
var isEnabled: Bool { get set }
```

## Discussion

Set this value to `false` when your app can’t or won’t respond to the action callbacks to avoid non-interactive buttons or UI elements.

## See Also

### Inspecting the interaction

- [`defaultCaptureSoundDisabled`](defaultcapturesounddisabled.md) — A Boolean value that indicates whether the default sound is in a disabled state.
