---
title: "peripheral(_:didModifyServices:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didmodifyservices:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didmodifyservices:)
kind: method
module: Core Bluetooth
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# peripheral(_:didModifyServices:)

*Instance Method*

Tells the delegate that a peripheral’s services changed.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didModifyServices invalidatedServices: [CBService])
```

## Parameters

- `peripheral`: The peripheral providing this information.
- `invalidatedServices`: A list of services invalidated by this change.

## Discussion

Core Bluetooth invokes this method whenever one or more services of a peripheral change. A peripheral’s services have changed if:

- The peripheral removes a service from its database.
- The peripheral adds a new service to its database.
- The peripheral adds back a previously-removed service, but at a different location in the database.

The `invalidatedServices` parameter includes any changed services that you previously discovered; you can no longer use these services. You can use the [`discoverServices(_:)`](../cbperipheral/discoverservices(__)~60eb6c.md) method to discover any new services that the peripheral added to its database. Use this same method to find out whether any of the invalidated services that you were using (and want to continue using) now have a different location in the peripheral’s database.

## See Also

### Monitoring Changes to a Peripheral’s Name or Services

- [`peripheralDidUpdateName(_:)`](peripheraldidupdatename(__)~65e795.md) — Tells the delegate that a peripheral’s name changed.
