---
title: "peripheralData(withMeasuredPower:)"
path: /documentation/corelocation/clbeaconregion/peripheraldata(withmeasuredpower:)
url: https://developer.apple.com/documentation/corelocation/clbeaconregion/peripheraldata(withmeasuredpower:)
kind: method
module: Core Location
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)"
---

# peripheralData(withMeasuredPower:)

*Instance Method*

Retrieves data that you can use to advertise the current device as a beacon.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.15+ (deprecated 27.2)

```swift
func peripheralData(withMeasuredPower measuredPower: NSNumber?) -> NSMutableDictionary
```

## Parameters

- `measuredPower`: The received signal strength indicator (RSSI) value, measured in decibels, for the device. This value represents the measured strength of the beacon from one meter away that Core Location uses during ranging. Specify `nil` to use the default value for the device.

## Return Value

A dictionary of data that you can use in conjunction with a [`CBPeripheralManager`](../../corebluetooth/cbperipheralmanager.md) to advertise the current device as a beacon.

## Mentioned in

- [Turning an iOS device into an iBeacon device](../turning-an-ios-device-into-an-ibeacon-device.md)

## Discussion

The returned dictionary encodes the beacon’s identifying information, along with other information needed to advertise the beacon. You don’t need to access the dictionary contents directly. Pass the dictionary to the [`startAdvertising(_:)`](../../corebluetooth/cbperipheralmanager/startadvertising(__)~93a4f9.md) method of a [`CBPeripheralManager`](../../corebluetooth/cbperipheralmanager.md) to begin advertising the beacon.
