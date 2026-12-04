---
title: "add(_:identifier:assuming:)"
path: /documentation/corelocation/clmonitor-2r51v/add(_:identifier:assuming:)
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/add(_:identifier:assuming:)
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# add(_:identifier:assuming:)

*Instance Method*

Adds the monitoring condition with the identifier and initial state you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
func add(_ condition: any CLCondition, identifier: String, assuming state: CLMonitor.Event.State)
```

## Parameters

- `condition`: The condition to monitor.
- `identifier`: A string that identifies the monitored condition.
- `state`: The monitoring state to initialize the condition with.

## See Also

### Adding and removing conditions

- [`add(_:identifier:)`](add(__identifier_)~284f00.md) — Adds the given condition for monitoring.
- [`record(for:)`](record(for_)~d7a93d.md) — A record that contains a condition and the most recent event your app receives.
- [`remove(_:)`](remove(__)~429b14.md) — Removes the condition and its enclosed record associated with the identifier you provide.
