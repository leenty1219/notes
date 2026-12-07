---
title: "CTQuickSwitchState"
path: /documentation/coretelephony/ctquickswitchstate
url: https://developer.apple.com/documentation/coretelephony/ctquickswitchstate
kind: enum
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# CTQuickSwitchState

*Enumeration*

Values that describe a device’s quick switch status.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
enum CTQuickSwitchState
```

## Topics

### Creating a quick switch state value

- [`init(rawValue:)`](ctquickswitchstate/init(rawvalue_)~856649.md) — Initializes a quick switch state with the provided value.

### Quick switch states

- [`CTQuickSwitchState.active`](ctquickswitchstate/active.md) — This device is the active participant; cellular service is available on this device.
- [`CTQuickSwitchState.failed`](ctquickswitchstate/failed.md) — The framework couldn’t determine the state of the device due to an error.
- [`CTQuickSwitchState.notEnrolled`](ctquickswitchstate/notenrolled.md) — The device or phone number isn’t enrolled in quick switch.
- [`CTQuickSwitchState.passive`](ctquickswitchstate/passive.md) — This device is passive; cellular service is held by another device.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Checking the state of a device

- [`getDeviceState(_:)`](ctquickswitchmanager/getdevicestate(__)~74ec0c.md) — Gets the quick switch state of the current device.
- [`getPhoneNumberState(forSuffix:completion:)`](ctquickswitchmanager/getphonenumberstate(forsuffix_completion_)~fa4d54.md) — Queries the quick switch state for a phone number whose suffix matches the provided phone number suffix.
