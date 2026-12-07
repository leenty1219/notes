---
title: "CBCentralManagerState.unknown"
path: /documentation/corebluetooth/cbcentralmanagerstate/unknown
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerstate/unknown
kind: case
module: Core Bluetooth
platforms: "iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# CBCentralManagerState.unknown

*Case*

The manager’s state is unknown.

**Availability:** iOS 5.0+ (deprecated 10.0), iPadOS 5.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
case unknown
```

## Discussion

This is a temporary state. Once Core Bluetooth initializes or resets, it updates the state value.

## See Also

### Constants

- [`CBCentralManagerState.poweredOff`](poweredoff.md) — A state that indicates Bluetooth is currently powered off. *(deprecated)*
- [`CBCentralManagerState.poweredOn`](poweredon.md) — A state that indicates Bluetooth is currently powered on and available to use. *(deprecated)*
- [`CBCentralManagerState.resetting`](resetting.md) — A state that indicates the connection with the system service was momentarily lost. *(deprecated)*
- [`CBCentralManagerState.unauthorized`](unauthorized.md) — A state that indicates the application isn’t authorized to use the Bluetooth low energy role. *(deprecated)*
- [`CBCentralManagerState.unsupported`](unsupported.md) — A state that indicates this device doesn’t support the Bluetooth low energy central or client role. *(deprecated)*
