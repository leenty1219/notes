---
title: "GCRacingWheelDidConnect"
path: /documentation/foundation/nsnotification/name-swift.struct/gcracingwheeldidconnect
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/gcracingwheeldidconnect
kind: property
module: Foundation
platforms: "Mac Catalyst 16.0+, macOS 13.0+"
---

# GCRacingWheelDidConnect

*Type Property*

A notification that posts after a racing wheel controller connects to the device.

**Availability:** Mac Catalyst 16.0+, macOS 13.0+

```swift
static let GCRacingWheelDidConnect: NSNotification.Name
```

## Discussion

The notification object is the [`GCRacingWheel`](../../../gamecontroller/gcracingwheel.md) object that connects to the device.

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
- [`GCMouseDidStopBeingCurrent`](gcmousedidstopbeingcurrent.md) — A notification that posts when a mouse stops being the most recent mouse that the user connects.
- [`GCRacingWheelDidDisconnect`](gcracingwheeldiddisconnect.md) — A notification that posts after a racing wheel controller disconnects from the device.
