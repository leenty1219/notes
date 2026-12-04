---
title: "delegate"
path: /documentation/coretelephony/ctquickswitchmanager/delegate-swift.property
url: https://developer.apple.com/documentation/coretelephony/ctquickswitchmanager/delegate-swift.property
kind: property
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# delegate

*Instance Property*

An object the system notifies to respond to quick switch events.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
weak var delegate: (any CTQuickSwitchManager.Delegate)? { get set }
```

## See Also

### Adopting iPhone quick switch

- [`CTQuickSwitchManager`](../ctquickswitchmanager.md) — An object that enables an app to register and query a device’s quick switch state.
- [`CTQuickSwitchManager.Delegate`](delegate-swift.protocol.md) — Methods you implement to respond to changes in a device’s quick switch state.
