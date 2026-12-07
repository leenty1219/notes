---
title: "GCMouseDidStopBeingCurrent"
path: /documentation/foundation/nsnotification/name-swift.struct/gcmousedidstopbeingcurrent
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/gcmousedidstopbeingcurrent
kind: property
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# GCMouseDidStopBeingCurrent

*Type Property*

A notification that posts when a mouse stops being the most recent mouse that the user connects.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
static let GCMouseDidStopBeingCurrent: NSNotification.Name
```

## Discussion

The notification object is a [`GCMouse`](../../../gamecontroller/gcmouse.md) object that represents the previous current mouse. For example, if you set any of the mouse input change handlers, unset them when you receive this notification.

The system posts this notification on the main actor.

## See Also

### Game Controller

- [`GCControllerDidConnect`](gccontrollerdidconnect.md) — A notification that posts after a controller connects to the device.
- [`GCControllerDidDisconnect`](gccontrollerdiddisconnect.md) — A notification that posts after a controller disconnects from the device.
- [`GCControllerDidBecomeCurrent`](gccontrollerdidbecomecurrent.md) — A notification that posts when a controller becomes the current controller.
- [`GCControllerDidStopBeingCurrent`](gccontrollerdidstopbeingcurrent.md) — A notification that posts when a controller stops being the current controller.
- [`GCControllerUserCustomizationsDidChange`](gccontrollerusercustomizationsdidchange.md) — A notification that posts when the user customizes the button mappings or other settings of a controller.
- [`GCKeyboardDidConnect`](gckeyboarddidconnect.md) — A notification that posts after a keyboard connects to the device.
- [`GCKeyboardDidDisconnect`](gckeyboarddiddisconnect.md) — A notification that posts after a single keyboard, or the last of multiple keyboards, disconnects from the device.
- [`GCMouseDidBecomeCurrent`](gcmousedidbecomecurrent.md) — A notification that posts when a mouse becomes the most recent mouse that the user connects.
- [`GCMouseDidConnect`](gcmousedidconnect.md) — A notification that posts after a mouse connects to the device.
- [`GCMouseDidDisconnect`](gcmousediddisconnect.md) — A notification that posts after a mouse disconnects from the device.
- [`GCRacingWheelDidConnect`](gcracingwheeldidconnect.md) — A notification that posts after a racing wheel controller connects to the device.
- [`GCRacingWheelDidDisconnect`](gcracingwheeldiddisconnect.md) — A notification that posts after a racing wheel controller disconnects from the device.
