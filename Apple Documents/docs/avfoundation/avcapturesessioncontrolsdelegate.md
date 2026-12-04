---
title: "AVCaptureSessionControlsDelegate"
path: /documentation/avfoundation/avcapturesessioncontrolsdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturesessioncontrolsdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# AVCaptureSessionControlsDelegate

*Protocol*

A protocol that defines the interface to respond to capture control activation and presentation events.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
protocol AVCaptureSessionControlsDelegate : NSObjectProtocol
```

## Mentioned in

- [Enhancing your app experience with the Camera Control](enhancing-your-app-experience-with-the-camera-control.md)

## Topics

### Responding to control events

- [`sessionControlsDidBecomeActive(_:)`](avcapturesessioncontrolsdelegate/sessioncontrolsdidbecomeactive(__)~e6f832.md) — Tells the delegate when a capture session’s controls become active and available for interaction.
- [`sessionControlsWillEnterFullscreenAppearance(_:)`](avcapturesessioncontrolsdelegate/sessioncontrolswillenterfullscreenappearance(__)~41c256.md) — Tells the delegate when a capture session’s controls are about to enter a fullscreen appearance.
- [`sessionControlsWillExitFullscreenAppearance(_:)`](avcapturesessioncontrolsdelegate/sessioncontrolswillexitfullscreenappearance(__)~221611.md) — Tells the delegate when a capture session’s controls are about to exit a fullscreen appearance.
- [`sessionControlsDidBecomeInactive(_:)`](avcapturesessioncontrolsdelegate/sessioncontrolsdidbecomeinactive(__)~21280e.md) — Tells the delegate when a capture session’s controls become inactive and unavailable for interaction.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Configuring capture controls

- [`supportsControls`](avcapturesession/supportscontrols.md) — A Boolean value that indicates whether a capture session supports controls.
- [`maxControlsCount`](avcapturesession/maxcontrolscount.md) — The maximum number of controls a capture session supports.
- [`controls`](avcapturesession/controls.md) — The controls that allow configuring the camera system from device hardware.
- [`canAddControl(_:)`](avcapturesession/canaddcontrol(__)~6bf1b7.md) — Returns a Boolean value that indicates whether a capture session add the specified control.
- [`addControl(_:)`](avcapturesession/addcontrol(__)~4ea482.md) — Adds a control to a capture session.
- [`removeControl(_:)`](avcapturesession/removecontrol(__)~9e1e2a.md) — Removes a control from a capture session.
- [`setControlsDelegate(_:queue:)`](avcapturesession/setcontrolsdelegate(__queue_)~1bbdd1.md) — Sets a delegate object for the system to call when it activates and presents controls.
- [`controlsDelegate`](avcapturesession/controlsdelegate.md) — A delegate object that observes changes to the state of capture controls.
- [`controlsDelegateCallbackQueue`](avcapturesession/controlsdelegatecallbackqueue.md) — The dispatch queue on which the system calls controls delegate methods.
