---
title: "quickSwitchManager(_:didChangeTo:)"
path: /documentation/coretelephony/ctquickswitchmanager/delegate-swift.protocol/quickswitchmanager(_:didchangeto:)
url: https://developer.apple.com/documentation/coretelephony/ctquickswitchmanager/delegate-swift.protocol/quickswitchmanager(_:didchangeto:)
kind: method
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# quickSwitchManager(_:didChangeTo:)

*Instance Method*

Indicates there’s been a change in device’s quick switch state.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
optional func quickSwitchManager(_ quickSwitchManager: CTQuickSwitchManager, didChangeTo state: CTQuickSwitchState)
```

## Discussion

Implement this method to receive notification when the device’s quick switch state changes.

## See Also

### Related Documentation

- [`CTQuickSwitchState`](../../ctquickswitchstate.md) — Values that describe a device’s quick switch status.
