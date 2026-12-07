---
title: "controls"
path: /documentation/avfoundation/avcapturesession/controls
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/controls
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# controls

*Instance Property*

The controls that allow configuring the camera system from device hardware.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var controls: [AVCaptureControl] { get }
```

## Discussion

You modify the contents of this array by calling the [`addControl(_:)`](addcontrol(__)~4ea482.md) and [`removeControl(_:)`](removecontrol(__)~9e1e2a.md) methods.

## See Also

### Configuring capture controls

- [`supportsControls`](supportscontrols.md) — A Boolean value that indicates whether a capture session supports controls.
- [`maxControlsCount`](maxcontrolscount.md) — The maximum number of controls a capture session supports.
- [`canAddControl(_:)`](canaddcontrol(__)~6bf1b7.md) — Returns a Boolean value that indicates whether a capture session add the specified control.
- [`addControl(_:)`](addcontrol(__)~4ea482.md) — Adds a control to a capture session.
- [`removeControl(_:)`](removecontrol(__)~9e1e2a.md) — Removes a control from a capture session.
- [`setControlsDelegate(_:queue:)`](setcontrolsdelegate(__queue_)~1bbdd1.md) — Sets a delegate object for the system to call when it activates and presents controls.
- [`AVCaptureSessionControlsDelegate`](../avcapturesessioncontrolsdelegate.md) — A protocol that defines the interface to respond to capture control activation and presentation events.
- [`controlsDelegate`](controlsdelegate.md) — A delegate object that observes changes to the state of capture controls.
- [`controlsDelegateCallbackQueue`](controlsdelegatecallbackqueue.md) — The dispatch queue on which the system calls controls delegate methods.
