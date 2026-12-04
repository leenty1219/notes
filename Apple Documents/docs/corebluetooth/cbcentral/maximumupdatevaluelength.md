---
title: "maximumUpdateValueLength"
path: /documentation/corebluetooth/cbcentral/maximumupdatevaluelength
url: https://developer.apple.com/documentation/corebluetooth/cbcentral/maximumupdatevaluelength
kind: property
module: Core Bluetooth
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# maximumUpdateValueLength

*Instance Property*

The maximum amount of data, in bytes, that the central can receive in a single notification or indication.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var maximumUpdateValueLength: Int { get }
```

## Topics

### Related Documentation

- [`updateValue(_:for:onSubscribedCentrals:)`](../cbperipheralmanager/updatevalue(__for_onsubscribedcentrals_)~789d68.md) — Send an updated characteristic value to one or more subscribed centrals, using a notification or indication.
