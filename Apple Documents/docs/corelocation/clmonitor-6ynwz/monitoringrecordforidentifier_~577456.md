---
title: "monitoringRecordForIdentifier:"
path: /documentation/corelocation/clmonitor-6ynwz/monitoringrecordforidentifier:
url: https://developer.apple.com/documentation/corelocation/clmonitor-6ynwz/monitoringrecordforidentifier:
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# monitoringRecordForIdentifier:

*Instance Method*

Gets the monitoring record containing the condition and most recent monitoring event for the identifier you supply, if applicable.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
- (CLMonitoringRecord *) monitoringRecordForIdentifier:(NSString *) identifier;
```

## Parameters

- `identifier`: A string that identifies the monitoring record.

## Return Value

The monitoring record; otherwise, [`nil`](../../objectivec/nil-227m0.md).

## See Also

### Adding and removing conditions

- [`addConditionForMonitoring:identifier:`](addconditionformonitoring_identifier_~c384e4.md) — Adds a condition to monitor with the identifier you provide.
- [`addConditionForMonitoring:identifier:assumedState:`](addconditionformonitoring_identifier_assumedstate_~f9969c.md) — Adds a condition to monitor with the state and identifier you provide.
- [`removeConditionFromMonitoringWithIdentifier:`](removeconditionfrommonitoringwithidentifier_~5371d9.md) — Removes the monitoring record with the identifier from monitoring.
