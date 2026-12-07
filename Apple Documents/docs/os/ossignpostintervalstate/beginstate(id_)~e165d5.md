---
title: "beginState(id:)"
path: /documentation/os/ossignpostintervalstate/beginstate(id:)
url: https://developer.apple.com/documentation/os/ossignpostintervalstate/beginstate(id:)
kind: method
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# beginState(id:)

*Type Method*

Recreates interval state from the specified signpost ID.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
static func beginState(id: OSSignpostID) -> OSSignpostIntervalState
```

## Parameters

- `id`: The signpost ID you use to begin the signposted interval.

## Return Value

The recreated interval state.

## Discussion

> **Important**
>
>  Recreating interval state to end a signposted interval bypasses runtime assertions that check for consistency between the beginning and the end of the interval.
