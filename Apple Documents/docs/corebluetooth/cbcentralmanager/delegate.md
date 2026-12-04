---
title: "delegate"
path: /documentation/corebluetooth/cbcentralmanager/delegate
url: https://developer.apple.com/documentation/corebluetooth/cbcentralmanager/delegate
kind: property
module: Core Bluetooth
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# delegate

*Instance Property*

The delegate object that you want to receive central manager events.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
weak var delegate: (any CBCentralManagerDelegate)? { get set }
```

## Discussion

For information about how to implement your central manager delegate, see [`CBCentralManagerDelegate`](../cbcentralmanagerdelegate.md).
