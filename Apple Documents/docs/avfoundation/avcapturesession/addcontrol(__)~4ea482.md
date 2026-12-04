---
title: "addControl(_:)"
path: /documentation/avfoundation/avcapturesession/addcontrol(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturesession/addcontrol(_:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# addControl(_:)

*Instance Method*

Adds a control to a capture session.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
func addControl(_ control: AVCaptureControl)
```

## Parameters

- `control`: The capture control to add.

## Mentioned in

- [Enhancing your app experience with the Camera Control](../enhancing-your-app-experience-with-the-camera-control.md)

## Discussion

A capture session may not be able to add a control due to configuration reasons or limits of the host platform. Before calling this method, determine whether you can successfully add a control by calling the capture session’s [`canAddControl(_:)`](canaddcontrol(__)~6bf1b7.md) method.

You may call this method while the session is running.

> **Important**
>
>  For a control to become active, you must set a [`AVCaptureSessionControlsDelegate`](../avcapturesessioncontrolsdelegate.md) on the session.

## See Also

### Configuring capture controls

- [`supportsControls`](supportscontrols.md) — A Boolean value that indicates whether a capture session supports controls.
- [`maxControlsCount`](maxcontrolscount.md) — The maximum number of controls a capture session supports.
- [`controls`](controls.md) — The controls that allow configuring the camera system from device hardware.
- [`canAddControl(_:)`](canaddcontrol(__)~6bf1b7.md) — Returns a Boolean value that indicates whether a capture session add the specified control.
- [`removeControl(_:)`](removecontrol(__)~9e1e2a.md) — Removes a control from a capture session.
- [`setControlsDelegate(_:queue:)`](setcontrolsdelegate(__queue_)~1bbdd1.md) — Sets a delegate object for the system to call when it activates and presents controls.
- [`AVCaptureSessionControlsDelegate`](../avcapturesessioncontrolsdelegate.md) — A protocol that defines the interface to respond to capture control activation and presentation events.
- [`controlsDelegate`](controlsdelegate.md) — A delegate object that observes changes to the state of capture controls.
- [`controlsDelegateCallbackQueue`](controlsdelegatecallbackqueue.md) — The dispatch queue on which the system calls controls delegate methods.
