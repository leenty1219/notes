---
title: "remove(_:)"
path: /documentation/corelocation/clmonitor-2r51v/remove(_:)
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/remove(_:)
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# remove(_:)

*Instance Method*

Removes the condition and its enclosed record associated with the identifier you provide.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
func remove(_ identifier: String)
```

## Parameters

- `identifier`: A string that identifies the monitored condition.

## See Also

### Adding and removing conditions

- [`add(_:identifier:)`](add(__identifier_)~284f00.md) — Adds the given condition for monitoring.
- [`add(_:identifier:assuming:)`](add(__identifier_assuming_)~9d09f2.md) — Adds the monitoring condition with the identifier and initial state you specify.
- [`record(for:)`](record(for_)~d7a93d.md) — A record that contains a condition and the most recent event your app receives.
