---
title: "canAddControl(_:)"
path: /documentation/avfoundation/avcapturesession/canaddcontrol(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/canaddcontrol(_:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# canAddControl(_:)

*Instance Method*

Returns a Boolean value that indicates whether a capture session add the specified control.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
func canAddControl(_ control: AVCaptureControl) -> Bool
```

## Parameters

- `control`: The capture control to add.

## Return Value

[`true`](../../swift/true.md) if the capture session can add the control; otherwise, [`false`](../../swift/false.md).

## Mentioned in

- [Enhancing your app experience with the Camera Control](../enhancing-your-app-experience-with-the-camera-control.md)

## Discussion

Call this method to determine whether you can successfully add a control to a capture session using the [`addControl(_:)`](addcontrol(__)~4ea482.md) method. A capture session may not be able to add a control due to its current session configuration or if unsupported by the host platform.

## See Also

### Configuring capture controls

- [`supportsControls`](supportscontrols.md) — A Boolean value that indicates whether a capture session supports controls.
- [`maxControlsCount`](maxcontrolscount.md) — The maximum number of controls a capture session supports.
- [`controls`](controls.md) — The controls that allow configuring the camera system from device hardware.
- [`addControl(_:)`](addcontrol(__)~4ea482.md) — Adds a control to a capture session.
- [`removeControl(_:)`](removecontrol(__)~9e1e2a.md) — Removes a control from a capture session.
- [`setControlsDelegate(_:queue:)`](setcontrolsdelegate(__queue_)~1bbdd1.md) — Sets a delegate object for the system to call when it activates and presents controls.
- [`AVCaptureSessionControlsDelegate`](../avcapturesessioncontrolsdelegate.md) — A protocol that defines the interface to respond to capture control activation and presentation events.
- [`controlsDelegate`](controlsdelegate.md) — A delegate object that observes changes to the state of capture controls.
- [`controlsDelegateCallbackQueue`](controlsdelegatecallbackqueue.md) — The dispatch queue on which the system calls controls delegate methods.
