---
title: "local()"
path: /documentation/healthkit/hkdevice/local()
url: https://developer.apple.com/documentation/healthkit/hkdevice/local()
kind: method
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# local()

*Type Method*

returns a device object that represents the current device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func local() -> HKDevice
```

## Return Value

A device object representing the hardware (iPhone, iPod Touch, or Apple Watch) that is running the app.

## See Also

### Creating Device Objects

- [`init(name:manufacturer:model:hardwareVersion:firmwareVersion:softwareVersion:localIdentifier:udiDeviceIdentifier:)`](init(name_manufacturer_model_hardwareversion_firmwareversion_softwareversion_localidentifier_udideviceidentifier_)-3663q~69d05d.md) — Initializes a new device object.
