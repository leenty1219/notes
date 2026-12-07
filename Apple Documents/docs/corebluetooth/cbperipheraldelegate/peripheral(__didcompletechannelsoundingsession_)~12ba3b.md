---
title: "peripheral(_:didCompleteChannelSoundingSession:)"
path: /documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didcompletechannelsoundingsession:)
url: https://developer.apple.com/documentation/corebluetooth/cbperipheraldelegate/peripheral(_:didcompletechannelsoundingsession:)
kind: method
module: Core Bluetooth
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# peripheral(_:didCompleteChannelSoundingSession:)

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
optional func peripheral(_ peripheral: CBPeripheral, didCompleteChannelSoundingSession error: (any Error)?)
```

## Parameters

- `peripheral`: The peripheral providing this update.
- `error`: If an error occurred, the cause of the failure.

## Discussion

This method is called when a channel sounding session completes.
