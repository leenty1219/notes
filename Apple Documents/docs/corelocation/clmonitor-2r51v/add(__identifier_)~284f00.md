---
title: "add(_:identifier:)"
path: /documentation/corelocation/clmonitor-2r51v/add(_:identifier:)
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/add(_:identifier:)
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# add(_:identifier:)

*Instance Method*

Adds the given condition for monitoring.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
func add(_ Condition: any CLCondition, identifier: String)
```

## Parameters

- `Condition`: The condition to monitor.
- `identifier`: A string that identifies the monitored condition.

## Discussion

The framework encapsulates the condition in an instance of [`CLMonitor.Record`](record.md) and then associates the record, along with the condition with the given identifier. The initial state is [`CLRegionState.unknown`](../clregionstate/unknown.md).

## See Also

### Adding and removing conditions

- [`add(_:identifier:assuming:)`](add(__identifier_assuming_)~9d09f2.md) — Adds the monitoring condition with the identifier and initial state you specify.
- [`record(for:)`](record(for_)~d7a93d.md) — A record that contains a condition and the most recent event your app receives.
- [`remove(_:)`](remove(__)~429b14.md) — Removes the condition and its enclosed record associated with the identifier you provide.
