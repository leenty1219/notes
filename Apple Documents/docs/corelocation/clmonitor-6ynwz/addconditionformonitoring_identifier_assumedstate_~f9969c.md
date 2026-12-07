---
title: "addConditionForMonitoring:identifier:assumedState:"
path: /documentation/corelocation/clmonitor-6ynwz/addconditionformonitoring:identifier:assumedstate:
url: https://developer.apple.com/documentation/corelocation/clmonitor-6ynwz/addconditionformonitoring:identifier:assumedstate:
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# addConditionForMonitoring:identifier:assumedState:

*Instance Method*

Adds a condition to monitor with the state and identifier you provide.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
- (void) addConditionForMonitoring:(CLCondition *) condition identifier:(NSString *) identifier assumedState:(CLMonitoringState) state;
```

## Parameters

- `condition`: A [`CLCondition`](../clcondition-swift.protocol.md) to monitor for.
- `identifier`: A string you use to identify this condition.
- `state`: A [`CLMonitoringState`](../clmonitoringstate.md) that satisfies `condition`.

## See Also

### Adding and removing conditions

- [`addConditionForMonitoring:identifier:`](addconditionformonitoring_identifier_~c384e4.md) — Adds a condition to monitor with the identifier you provide.
- [`monitoringRecordForIdentifier:`](monitoringrecordforidentifier_~577456.md) — Gets the monitoring record containing the condition and most recent monitoring event for the identifier you supply, if applicable.
- [`removeConditionFromMonitoringWithIdentifier:`](removeconditionfrommonitoringwithidentifier_~5371d9.md) — Removes the monitoring record with the identifier from monitoring.
