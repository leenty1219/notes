---
title: "callState"
path: /documentation/coretelephony/ctcall/callstate
url: https://developer.apple.com/documentation/coretelephony/ctcall/callstate
kind: property
module: Core Telephony
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# callState

*Instance Property*

The state of the cellular call.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var callState: String { get }
```

## Discussion

A cellular call’s initial state is either [`CTCallStateDialing`](../ctcallstatedialing.md) or [`CTCallStateIncoming`](../ctcallstateincoming.md). After establishing the call for all parties involved, the state transitions to [`CTCallStateConnected`](../ctcallstateconnected.md). When the call ends, the state transitions to [`CTCallStateDisconnected`](../ctcallstatedisconnected.md).

## See Also

### Obtaining Information About a Cellular Call

- [`callID`](callid.md) — A unique identifier for the cellular call. *(deprecated)*
