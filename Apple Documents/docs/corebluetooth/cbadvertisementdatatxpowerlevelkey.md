---
title: "CBAdvertisementDataTxPowerLevelKey"
path: /documentation/corebluetooth/cbadvertisementdatatxpowerlevelkey
url: https://developer.apple.com/documentation/corebluetooth/cbadvertisementdatatxpowerlevelkey
kind: var
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBAdvertisementDataTxPowerLevelKey

*Global Variable*

The transmit power of a peripheral.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
let CBAdvertisementDataTxPowerLevelKey: String
```

## Discussion

The value associated with this key is an instance of [`NSNumber`](../foundation/nsnumber.md).

This key and value are available if the peripheral provides its transmitting power level in its advertising packet. You can calculate the path loss by comparing the RSSI value with the transmitting power level.

## See Also

### Advertisement Keys

- [`CBAdvertisementDataLocalNameKey`](cbadvertisementdatalocalnamekey.md) — The local name of a peripheral.
- [`CBAdvertisementDataManufacturerDataKey`](cbadvertisementdatamanufacturerdatakey.md) — The manufacturer data of a peripheral.
- [`CBAdvertisementDataServiceDataKey`](cbadvertisementdataservicedatakey.md) — A dictionary that contains service-specific advertisement data.
- [`CBAdvertisementDataServiceUUIDsKey`](cbadvertisementdataserviceuuidskey.md) — An array of service UUIDs.
- [`CBAdvertisementDataOverflowServiceUUIDsKey`](cbadvertisementdataoverflowserviceuuidskey.md) — An array of UUIDs found in the overflow area of the advertisement data.
- [`CBAdvertisementDataIsConnectable`](cbadvertisementdataisconnectable.md) — A Boolean value that indicates whether the advertising event type is connectable.
- [`CBAdvertisementDataSolicitedServiceUUIDsKey`](cbadvertisementdatasolicitedserviceuuidskey.md) — An array of solicited service UUIDs.
