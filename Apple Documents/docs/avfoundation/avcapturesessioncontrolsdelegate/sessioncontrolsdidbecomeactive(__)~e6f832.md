---
title: "sessionControlsDidBecomeActive(_:)"
path: /documentation/avfoundation/avcapturesessioncontrolsdelegate/sessioncontrolsdidbecomeactive(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesessioncontrolsdelegate/sessioncontrolsdidbecomeactive(_:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# sessionControlsDidBecomeActive(_:)

*Instance Method*

Tells the delegate when a capture session’s controls become active and available for interaction.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
func sessionControlsDidBecomeActive(_ session: AVCaptureSession)
```

## Parameters

- `session`: The capture session with active controls.

## See Also

### Responding to control events

- [`sessionControlsWillEnterFullscreenAppearance(_:)`](sessioncontrolswillenterfullscreenappearance(__)~41c256.md) — Tells the delegate when a capture session’s controls are about to enter a fullscreen appearance.
- [`sessionControlsWillExitFullscreenAppearance(_:)`](sessioncontrolswillexitfullscreenappearance(__)~221611.md) — Tells the delegate when a capture session’s controls are about to exit a fullscreen appearance.
- [`sessionControlsDidBecomeInactive(_:)`](sessioncontrolsdidbecomeinactive(__)~21280e.md) — Tells the delegate when a capture session’s controls become inactive and unavailable for interaction.
