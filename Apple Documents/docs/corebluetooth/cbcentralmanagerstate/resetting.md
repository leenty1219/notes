---
title: "CBCentralManagerState.resetting"
path: /documentation/corebluetooth/cbcentralmanagerstate/resetting
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerstate/resetting
kind: case
module: Core Bluetooth
platforms: "iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# CBCentralManagerState.resetting

*Case*

A state that indicates the connection with the system service was momentarily lost.

**Availability:** iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
case resetting
```

## Discussion

This state indicates that Bluetooth is trying to reconnect. Once it does, Core Bluetooth updates the state value.

## See Also

### Constants

- [`CBCentralManagerState.poweredOff`](poweredoff.md) — A state that indicates Bluetooth is currently powered off. *(deprecated)*
- [`CBCentralManagerState.poweredOn`](poweredon.md) — A state that indicates Bluetooth is currently powered on and available to use. *(deprecated)*
- [`CBCentralManagerState.unauthorized`](unauthorized.md) — A state that indicates the application isn’t authorized to use the Bluetooth low energy role. *(deprecated)*
- [`CBCentralManagerState.unknown`](unknown.md) — The manager’s state is unknown. *(deprecated)*
- [`CBCentralManagerState.unsupported`](unsupported.md) — A state that indicates this device doesn’t support the Bluetooth low energy central or client role. *(deprecated)*
