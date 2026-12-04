---
title: "CBAdvertisementDataServiceDataKey"
path: /documentation/corebluetooth/cbadvertisementdataservicedatakey
url: https://developer.apple.com/documentation/corebluetooth/cbadvertisementdataservicedatakey
kind: var
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBAdvertisementDataServiceDataKey

*Global Variable*

A dictionary that contains service-specific advertisement data.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
let CBAdvertisementDataServiceDataKey: String
```

## Discussion

The keys ([`CBUUID`](cbuuid.md) objects) represent CBService UUIDs, and the values ([`NSData`](../foundation/nsdata.md) objects) represent service-specific data.

## See Also

### Advertisement Keys

- [`CBAdvertisementDataLocalNameKey`](cbadvertisementdatalocalnamekey.md) — The local name of a peripheral.
- [`CBAdvertisementDataManufacturerDataKey`](cbadvertisementdatamanufacturerdatakey.md) — The manufacturer data of a peripheral.
- [`CBAdvertisementDataServiceUUIDsKey`](cbadvertisementdataserviceuuidskey.md) — An array of service UUIDs.
- [`CBAdvertisementDataOverflowServiceUUIDsKey`](cbadvertisementdataoverflowserviceuuidskey.md) — An array of UUIDs found in the overflow area of the advertisement data.
- [`CBAdvertisementDataTxPowerLevelKey`](cbadvertisementdatatxpowerlevelkey.md) — The transmit power of a peripheral.
- [`CBAdvertisementDataIsConnectable`](cbadvertisementdataisconnectable.md) — A Boolean value that indicates whether the advertising event type is connectable.
- [`CBAdvertisementDataSolicitedServiceUUIDsKey`](cbadvertisementdatasolicitedserviceuuidskey.md) — An array of solicited service UUIDs.
