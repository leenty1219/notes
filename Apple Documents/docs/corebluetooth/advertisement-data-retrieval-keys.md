---
title: "Advertisement Data Retrieval Keys"
path: /documentation/corebluetooth/advertisement-data-retrieval-keys
url: https://developer.apple.com/documentation/corebluetooth/advertisement-data-retrieval-keys
kind: collectionGroup
module: Core Bluetooth
---

# Advertisement Data Retrieval Keys

*API Collection*

Keys used to specify items in a dictionary of peripheral advertisement data.

## Topics

### Advertisement Keys

- [`CBAdvertisementDataLocalNameKey`](cbadvertisementdatalocalnamekey.md) — The local name of a peripheral.
- [`CBAdvertisementDataManufacturerDataKey`](cbadvertisementdatamanufacturerdatakey.md) — The manufacturer data of a peripheral.
- [`CBAdvertisementDataServiceDataKey`](cbadvertisementdataservicedatakey.md) — A dictionary that contains service-specific advertisement data.
- [`CBAdvertisementDataServiceUUIDsKey`](cbadvertisementdataserviceuuidskey.md) — An array of service UUIDs.
- [`CBAdvertisementDataOverflowServiceUUIDsKey`](cbadvertisementdataoverflowserviceuuidskey.md) — An array of UUIDs found in the overflow area of the advertisement data.
- [`CBAdvertisementDataTxPowerLevelKey`](cbadvertisementdatatxpowerlevelkey.md) — The transmit power of a peripheral.
- [`CBAdvertisementDataIsConnectable`](cbadvertisementdataisconnectable.md) — A Boolean value that indicates whether the advertising event type is connectable.
- [`CBAdvertisementDataSolicitedServiceUUIDsKey`](cbadvertisementdatasolicitedserviceuuidskey.md) — An array of solicited service UUIDs.

## See Also

### Discovering and Retrieving Peripherals

- [`centralManager(_:didDiscover:advertisementData:rssi:)`](cbcentralmanagerdelegate/centralmanager(__diddiscover_advertisementdata_rssi_)~80f7dc.md) — Tells the delegate the central manager discovered a peripheral while scanning for devices.
