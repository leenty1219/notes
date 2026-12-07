---
title: "sessionControlsWillEnterFullscreenAppearance(_:)"
path: /documentation/avfoundation/avcapturesessioncontrolsdelegate/sessioncontrolswillenterfullscreenappearance(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesessioncontrolsdelegate/sessioncontrolswillenterfullscreenappearance(_:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# sessionControlsWillEnterFullscreenAppearance(_:)

*Instance Method*

Tells the delegate when a capture session’s controls are about to enter a fullscreen appearance.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
func sessionControlsWillEnterFullscreenAppearance(_ session: AVCaptureSession)
```

## Parameters

- `session`: The capture session with controls that are entering a fullscreen appearance.

## Discussion

When controls enter a fullscreen appearance, your app should hide portions of its user interface, including duplicative or unnecessary elements. Few onscreen elements should be visible so people can focus on their control interactions while viewing the camera preview unobstructed.

## See Also

### Responding to control events

- [`sessionControlsDidBecomeActive(_:)`](sessioncontrolsdidbecomeactive(__)~e6f832.md) — Tells the delegate when a capture session’s controls become active and available for interaction.
- [`sessionControlsWillExitFullscreenAppearance(_:)`](sessioncontrolswillexitfullscreenappearance(__)~221611.md) — Tells the delegate when a capture session’s controls are about to exit a fullscreen appearance.
- [`sessionControlsDidBecomeInactive(_:)`](sessioncontrolsdidbecomeinactive(__)~21280e.md) — Tells the delegate when a capture session’s controls become inactive and unavailable for interaction.
