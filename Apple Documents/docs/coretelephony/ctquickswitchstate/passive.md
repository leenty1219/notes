---
title: "CTQuickSwitchState.passive"
path: /documentation/coretelephony/ctquickswitchstate/passive
url: https://developer.apple.com/documentation/coretelephony/ctquickswitchstate/passive
kind: case
module: Core Telephony
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# CTQuickSwitchState.passive

*Case*

This device is passive; cellular service is held by another device.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
case passive
```

## See Also

### Quick switch states

- [`CTQuickSwitchState.active`](active.md) — This device is the active participant; cellular service is available on this device.
- [`CTQuickSwitchState.failed`](failed.md) — The framework couldn’t determine the state of the device due to an error.
- [`CTQuickSwitchState.notEnrolled`](notenrolled.md) — The device or phone number isn’t enrolled in quick switch.
