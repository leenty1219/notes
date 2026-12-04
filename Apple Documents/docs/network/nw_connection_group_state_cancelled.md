---
title: "nw_connection_group_state_cancelled"
path: /documentation/network/nw_connection_group_state_cancelled
url: https://developer.apple.com/documentation/network/nw_connection_group_state_cancelled
kind: var
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# nw_connection_group_state_cancelled

*Global Variable*

The connection group has been canceled.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
var nw_connection_group_state_cancelled: nw_connection_group_state_t { get }
```

## See Also

### States

- [`nw_connection_group_state_invalid`](nw_connection_group_state_invalid.md) — The connection group is not valid.
- [`nw_connection_group_state_waiting`](nw_connection_group_state_waiting.md) — The connection group is waiting for a network path change.
- [`nw_connection_group_state_ready`](nw_connection_group_state_ready.md) — The connection group is joined, and ready to send and receive data.
- [`nw_connection_group_state_failed`](nw_connection_group_state_failed.md) — The connection group encountered a fatal error.
