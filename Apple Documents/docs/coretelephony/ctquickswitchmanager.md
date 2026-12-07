---
title: "CTQuickSwitchManager"
path: /documentation/coretelephony/ctquickswitchmanager
url: https://developer.apple.com/documentation/coretelephony/ctquickswitchmanager
kind: class
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# CTQuickSwitchManager

*Class*

An object that enables an app to register and query a device’s quick switch state.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class CTQuickSwitchManager
```

## Topics

### Getting the state of the device

- [`getDeviceState(_:)`](ctquickswitchmanager/getdevicestate(__)~74ec0c.md) — Gets the quick switch state of the current device.
- [`getPhoneNumberState(forSuffix:completion:)`](ctquickswitchmanager/getphonenumberstate(forsuffix_completion_)~fa4d54.md) — Queries the quick switch state for a phone number whose suffix matches the provided phone number suffix.

### Registering and unregistering a device

- [`registerForLaunch(onQuickSwitchStateEvents:)`](ctquickswitchmanager/registerforlaunch(onquickswitchstateevents_)~697b07.md) — Registers the calling app for background launch whenever the device’s quick switch state changes.
- [`unregisterForLaunch(onQuickSwitchStateEvents:)`](ctquickswitchmanager/unregisterforlaunch(onquickswitchstateevents_)~9d3949.md) — Removes the calling app’s registration for background launch on quick switch state changes.

### Responding to changes in the quick switch state

- [`delegate`](ctquickswitchmanager/delegate-swift.property.md) — An object the system notifies to respond to quick switch events.
- [`quickSwitchManager(_:didChangeTo:)`](ctquickswitchmanager/delegate-swift.protocol/quickswitchmanager(__didchangeto_)~a18b4c.md) — Indicates there’s been a change in device’s quick switch state.
- [`CTQuickSwitchState`](ctquickswitchstate.md) — Values that describe a device’s quick switch status.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Adopting iPhone quick switch

- [`delegate`](ctquickswitchmanager/delegate-swift.property.md) — An object the system notifies to respond to quick switch events.
- [`CTQuickSwitchManager.Delegate`](ctquickswitchmanager/delegate-swift.protocol.md) — Methods you implement to respond to changes in a device’s quick switch state.
