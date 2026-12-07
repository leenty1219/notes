---
title: "record(for:)"
path: /documentation/corelocation/clmonitor-2r51v/record(for:)
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/record(for:)
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# record(for:)

*Instance Method*

A record that contains a condition and the most recent event your app receives.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
func record(for identifier: String) -> CLMonitor.Record?
```

## Parameters

- `identifier`: A string that identifies the monitored condition.

## Return Value

Returns a [`CLMonitor.Record`](record.md), or `nil` if the system can’t find the identifier.

## See Also

### Adding and removing conditions

- [`add(_:identifier:)`](add(__identifier_)~284f00.md) — Adds the given condition for monitoring.
- [`add(_:identifier:assuming:)`](add(__identifier_assuming_)~9d09f2.md) — Adds the monitoring condition with the identifier and initial state you specify.
- [`remove(_:)`](remove(__)~429b14.md) — Removes the condition and its enclosed record associated with the identifier you provide.
