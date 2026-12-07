---
title: "currentCalls"
path: /documentation/coretelephony/ctcallcenter/currentcalls
url: https://developer.apple.com/documentation/coretelephony/ctcallcenter/currentcalls
kind: property
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# currentCalls

*Instance Property*

An array representing the cellular calls in progress.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var currentCalls: Set<CTCall>? { get }
```

## Discussion

An array containing a `CTCall` object for each cellular call in progress. If no calls are in progress, the value of this property is `nil`.

## See Also

### Responding to Cellular Call Events

- [`callEventHandler`](calleventhandler.md) — A closure dispatched when a call changes state. *(deprecated)*
