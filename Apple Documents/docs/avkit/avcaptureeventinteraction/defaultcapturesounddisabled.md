---
title: "defaultCaptureSoundDisabled"
path: /documentation/avkit/avcaptureeventinteraction/defaultcapturesounddisabled
url: https://developer.apple.com/documentation/avkit/avcaptureeventinteraction/defaultcapturesounddisabled
kind: property
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# defaultCaptureSoundDisabled

*Type Property*

A Boolean value that indicates whether the default sound is in a disabled state.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
class var defaultCaptureSoundDisabled: Bool { get set }
```

## Discussion

If `true`, you must handle sound playback for capture events manually using the [`play(_:)`](../avcaptureevent/play(__)~cda039.md) method.

> **Important**
>
> To use AirPods Camera Control, it must be available in your country or region. AirPods Camera Control is not currently available in the European Union.

## See Also

### Inspecting the interaction

- [`isEnabled`](isenabled.md) — A Boolean value that indicates whether this capture event interaction is in an enabled state.
