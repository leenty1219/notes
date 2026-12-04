---
title: "callEventHandler"
path: /documentation/coretelephony/ctcallcenter/calleventhandler
url: https://developer.apple.com/documentation/coretelephony/ctcallcenter/calleventhandler
kind: property
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# callEventHandler

*Instance Property*

A closure dispatched when a call changes state.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var callEventHandler: ((CTCall) -> Void)? { get set }
```

## See Also

### Responding to Cellular Call Events

- [`currentCalls`](currentcalls.md) — An array representing the cellular calls in progress. *(deprecated)*
