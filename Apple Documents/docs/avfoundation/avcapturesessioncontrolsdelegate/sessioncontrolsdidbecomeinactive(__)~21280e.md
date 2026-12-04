---
title: "sessionControlsDidBecomeInactive(_:)"
path: /documentation/avfoundation/avcapturesessioncontrolsdelegate/sessioncontrolsdidbecomeinactive(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesessioncontrolsdelegate/sessioncontrolsdidbecomeinactive(_:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# sessionControlsDidBecomeInactive(_:)

*Instance Method*

Tells the delegate when a capture session’s controls become inactive and unavailable for interaction.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
func sessionControlsDidBecomeInactive(_ session: AVCaptureSession)
```

## Parameters

- `session`: The capture session with inactive controls.

## See Also

### Responding to control events

- [`sessionControlsDidBecomeActive(_:)`](sessioncontrolsdidbecomeactive(__)~e6f832.md) — Tells the delegate when a capture session’s controls become active and available for interaction.
- [`sessionControlsWillEnterFullscreenAppearance(_:)`](sessioncontrolswillenterfullscreenappearance(__)~41c256.md) — Tells the delegate when a capture session’s controls are about to enter a fullscreen appearance.
- [`sessionControlsWillExitFullscreenAppearance(_:)`](sessioncontrolswillexitfullscreenappearance(__)~221611.md) — Tells the delegate when a capture session’s controls are about to exit a fullscreen appearance.
