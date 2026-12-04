---
title: "readRSSI(forDeviceComplete:device:info:error:)"
path: /documentation/objectivec/nsobject-swift.class/readrssi(fordevicecomplete:device:info:error:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/readrssi(fordevicecomplete:device:info:error:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# readRSSI(forDeviceComplete:device:info:error:)

*Instance Method*

**Availability:** macOS

```swift
func readRSSI(forDeviceComplete controller: Any!, device: IOBluetoothDevice!, info: UnsafeMutablePointer<BluetoothHCIRSSIInfo>!, error: IOReturn)
```

## Parameters

- `controller`: Controller object that sent this delegate message.
- `device`: The `IOBluetooth` device.
- `info`: A pointer to the info.

## Discussion

This delegate gets invoked when an RSSI command complete event occurs. This could occur because you invoked it by issuing a `-readRSSIForDevice:` command, or someone else did from another app on the same controller.
