---
title: "centralManager(_:didUpdateANCSAuthorizationFor:)"
path: /documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:didupdateancsauthorizationfor:)
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanagerdelegate/centralmanager(_:didupdateancsauthorizationfor:)
kind: method
module: Core Bluetooth
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# centralManager(_:didUpdateANCSAuthorizationFor:)

*Instance Method*

Tells the delegate the authorization status changed for a ANCS-requiring connected peripheral.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
optional func centralManager(_ central: CBCentralManager, didUpdateANCSAuthorizationFor peripheral: CBPeripheral)
```

## Parameters

- `central`: The central manager providing this information.
- `peripheral`: The [`CBPeripheral`](../cbperipheral.md) that caused the event.
