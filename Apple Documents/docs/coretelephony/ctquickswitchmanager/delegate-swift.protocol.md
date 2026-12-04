---
title: "CTQuickSwitchManager.Delegate"
path: /documentation/coretelephony/ctquickswitchmanager/delegate-swift.protocol
url: https://developer.apple.com/documentation/coretelephony/ctquickswitchmanager/delegate-swift.protocol
kind: protocol
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# CTQuickSwitchManager.Delegate

*Protocol*

Methods you implement to respond to changes in a device’s quick switch state.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
protocol Delegate : NSObjectProtocol
```

## Topics

### Responding to quick switch state changes

- [`quickSwitchManager(_:didChangeTo:)`](delegate-swift.protocol/quickswitchmanager(__didchangeto_)~a18b4c.md) — Indicates there’s been a change in device’s quick switch state.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Adopting iPhone quick switch

- [`CTQuickSwitchManager`](../ctquickswitchmanager.md) — An object that enables an app to register and query a device’s quick switch state.
- [`delegate`](delegate-swift.property.md) — An object the system notifies to respond to quick switch events.
