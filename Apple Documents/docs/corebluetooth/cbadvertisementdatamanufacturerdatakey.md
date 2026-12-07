---
title: "CBAdvertisementDataManufacturerDataKey"
path: /documentation/corebluetooth/cbadvertisementdatamanufacturerdatakey
url: https://developer.apple.com/documentation/corebluetooth/cbadvertisementdatamanufacturerdatakey
kind: var
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CBAdvertisementDataManufacturerDataKey

*Global Variable*

The manufacturer data of a peripheral.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
let CBAdvertisementDataManufacturerDataKey: String
```

## Discussion

The value associated with this key is an [`NSData`](../foundation/nsdata.md) object.

## See Also

### Advertisement Keys

- [`CBAdvertisementDataLocalNameKey`](cbadvertisementdatalocalnamekey.md) — The local name of a peripheral.
- [`CBAdvertisementDataServiceDataKey`](cbadvertisementdataservicedatakey.md) — A dictionary that contains service-specific advertisement data.
- [`CBAdvertisementDataServiceUUIDsKey`](cbadvertisementdataserviceuuidskey.md) — An array of service UUIDs.
- [`CBAdvertisementDataOverflowServiceUUIDsKey`](cbadvertisementdataoverflowserviceuuidskey.md) — An array of UUIDs found in the overflow area of the advertisement data.
- [`CBAdvertisementDataTxPowerLevelKey`](cbadvertisementdatatxpowerlevelkey.md) — The transmit power of a peripheral.
- [`CBAdvertisementDataIsConnectable`](cbadvertisementdataisconnectable.md) — A Boolean value that indicates whether the advertising event type is connectable.
- [`CBAdvertisementDataSolicitedServiceUUIDsKey`](cbadvertisementdatasolicitedserviceuuidskey.md) — An array of solicited service UUIDs.
