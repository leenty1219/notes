---
title: "controlsDelegate"
path: /documentation/avfoundation/avcapturesession/controlsdelegate
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/controlsdelegate
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# controlsDelegate

*Instance Property*

A delegate object that observes changes to the state of capture controls.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var controlsDelegate: (any AVCaptureSessionControlsDelegate)? { get }
```

## Discussion

Call the [`setControlsDelegate(_:queue:)`](setcontrolsdelegate(__queue_)~1bbdd1.md) method to set the controls delegate for a session.

> **Important**
>
>  You must specify a controls delegate for controls to become active.

## See Also

### Configuring capture controls

- [`supportsControls`](supportscontrols.md) — A Boolean value that indicates whether a capture session supports controls.
- [`maxControlsCount`](maxcontrolscount.md) — The maximum number of controls a capture session supports.
- [`controls`](controls.md) — The controls that allow configuring the camera system from device hardware.
- [`canAddControl(_:)`](canaddcontrol(__)~6bf1b7.md) — Returns a Boolean value that indicates whether a capture session add the specified control.
- [`addControl(_:)`](addcontrol(__)~4ea482.md) — Adds a control to a capture session.
- [`removeControl(_:)`](removecontrol(__)~9e1e2a.md) — Removes a control from a capture session.
- [`setControlsDelegate(_:queue:)`](setcontrolsdelegate(__queue_)~1bbdd1.md) — Sets a delegate object for the system to call when it activates and presents controls.
- [`AVCaptureSessionControlsDelegate`](../avcapturesessioncontrolsdelegate.md) — A protocol that defines the interface to respond to capture control activation and presentation events.
- [`controlsDelegateCallbackQueue`](controlsdelegatecallbackqueue.md) — The dispatch queue on which the system calls controls delegate methods.
