---
title: "peripheralManager(_:didReceiveRead:)"
path: /documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didreceiveread:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheralmanagerdelegate/peripheralmanager(_:didreceiveread:)
kind: method
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheralManager(_:didReceiveRead:)

*Instance Method*

Tells the delegate that a local peripheral received an Attribute Protocol (ATT) read request for a characteristic with a dynamic value.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheralManager(_ peripheral: CBPeripheralManager, didReceiveRead request: CBATTRequest)
```

## Parameters

- `peripheral`: The peripheral manager that received the request.
- `request`: A [`CBATTRequest`](../cbattrequest.md) object that represents a request to read a characteristic’s value.

## Discussion

When you receive this callback, call the [`respond(to:withResult:)`](../cbperipheralmanager/respond(to_withresult_)~58e103.md) method of the [`CBPeripheralManager`](../cbperipheralmanager.md) class exactly once to respond to the read request.

## See Also

### Receiving Read and Write Requests

- [`peripheralManager(_:didReceiveWrite:)`](peripheralmanager(__didreceivewrite_)~8fee7c.md) — Tells the delegate that a local peripheral device received an Attribute Protocol (ATT) write request for a characteristic with a dynamic value.
