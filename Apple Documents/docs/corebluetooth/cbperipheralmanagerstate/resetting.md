---
title: "CBPeripheralManagerState.resetting"
path: /documentation/corebluetooth/cbperipheralmanagerstate/resetting
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerstate/resetting
kind: case
module: Core Bluetooth
platforms: "iOS 6.0+ (deprecated 10.0), iPadOS 6.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# CBPeripheralManagerState.resetting

*Case*

A manager state that indicates the connection with the system service was momentarily lost.

**Availability:** iOS 6.0+ (deprecated 10.0), iPadOS 6.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.9+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
case resetting
```

## Discussion

When the manager is in this state, an update is imminent.

## See Also

### Constants

- [`CBPeripheralManagerState.unknown`](unknown.md) — A manager state that indicates the current state of the peripheral manager is unknown. *(deprecated)*
- [`CBPeripheralManagerState.unsupported`](unsupported.md) — A manager state that indicates the platform doesn’t support the Bluetooth low energy peripheral/server role. *(deprecated)*
- [`CBPeripheralManagerState.unauthorized`](unauthorized.md) — A manager state that indicates the app isn’t authorized to use the Bluetooth low energy peripheral/server role. *(deprecated)*
- [`CBPeripheralManagerState.poweredOff`](poweredoff.md) — A manager state that indicates Bluetooth is currently powered off. *(deprecated)*
- [`CBPeripheralManagerState.poweredOn`](poweredon.md) — A manager state that indicates Bluetooth is currently powered on and is available to use. *(deprecated)*
