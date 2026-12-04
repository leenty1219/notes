---
title: "peripheral(_:didReceive:error:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didreceive:error:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didreceive:error:)
kind: method
module: Core Bluetooth
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# peripheral(_:didReceive:error:)

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didReceive results: CBChannelSoundingProcedureResults?, error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral providing this update.
- `results`: An object containing the results of a channel sounding procedure.
- `error`: If an error occurred, the cause of the failure.

## Discussion

This method returns the results of a channel sounding procedure.
