---
title: "sessionControlsWillExitFullscreenAppearance(_:)"
path: /documentation/avfoundation/avcapturesessioncontrolsdelegate/sessioncontrolswillexitfullscreenappearance(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesessioncontrolsdelegate/sessioncontrolswillexitfullscreenappearance(_:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# sessionControlsWillExitFullscreenAppearance(_:)

*Instance Method*

Tells the delegate when a capture session’s controls are about to exit a fullscreen appearance.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
func sessionControlsWillExitFullscreenAppearance(_ session: AVCaptureSession)
```

## Parameters

- `session`: The capture session with controls that are exiting a fullscreen appearance.

## Discussion

When your app receives this callback, it should resume showing portions of the interface it hid when controls entered a fullscreen appearance.

The system calls this method before [`sessionControlsDidBecomeInactive(_:)`](sessioncontrolsdidbecomeinactive(__)~21280e.md).

## See Also

### Responding to control events

- [`sessionControlsDidBecomeActive(_:)`](sessioncontrolsdidbecomeactive(__)~e6f832.md) — Tells the delegate when a capture session’s controls become active and available for interaction.
- [`sessionControlsWillEnterFullscreenAppearance(_:)`](sessioncontrolswillenterfullscreenappearance(__)~41c256.md) — Tells the delegate when a capture session’s controls are about to enter a fullscreen appearance.
- [`sessionControlsDidBecomeInactive(_:)`](sessioncontrolsdidbecomeinactive(__)~21280e.md) — Tells the delegate when a capture session’s controls become inactive and unavailable for interaction.
