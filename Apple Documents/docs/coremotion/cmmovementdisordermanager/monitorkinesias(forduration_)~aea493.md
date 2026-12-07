---
title: "monitorKinesias(forDuration:)"
path: /documentation/coremotion/cmmovementdisordermanager/monitorkinesias(forduration:)
url: https://developer.apple.com/documentation/coremotion/cmmovementdisordermanager/monitorkinesias(forduration:)
kind: method
module: Core Motion
platforms: "watchOS 5.0+"
---

# monitorKinesias(forDuration:)

*Instance Method*

Calculate and store tremor and dyskinetic symptom results for the duration of the specified time interval.

**Availability:** watchOS 5.0+

```swift
func monitorKinesias(forDuration duration: TimeInterval)
```

## Parameters

- `duration`: The monitoring duration in seconds. The maximum duration is seven days.

## Mentioned in

- [Getting movement disorder symptom data](../getting-movement-disorder-symptom-data.md)

## Discussion

Call this method to begin monitoring, calculating, and storing tremor and dyskinetic symptom results. The manager stores results for a period of seven days after the time of recording. You can access the results at any time within that seven-day interval, after which they expire. To retrieve these results, call the [`queryTremor(from:to:withHandler:)`](querytremor(from_to_withhandler_)~eea623.md) and [`queryDyskineticSymptom(from:to:withHandler:)`](querydyskineticsymptom(from_to_withhandler_)~1e1c4d.md) methods.

To determine whether the results are currently being monitored and calculated, call the [`monitorKinesiasExpirationDate()`](monitorkinesiasexpirationdate().md) method. The maximum monitoring duration is seven days. In order to continue monitoring beyond the expiration date, you need to renew your subscription by calling [`monitorKinesias(forDuration:)`](monitorkinesias(forduration_)~aea493.md) again before the monitoring period expires. Note that repeated calls allow you to extend monitoring, but not shorten it.

## See Also

### Related Documentation

- [`queryTremor(from:to:withHandler:)`](querytremor(from_to_withhandler_)~eea623.md) — Query for tremor results from the provided time interval.
- [`queryDyskineticSymptom(from:to:withHandler:)`](querydyskineticsymptom(from_to_withhandler_)~1e1c4d.md) — Query for dyskinetic symptoms from the provided time interval.

### Recording Movement Disorders

- [`monitorKinesiasExpirationDate()`](monitorkinesiasexpirationdate().md) — Returns the expiration date for the most recent monitoring period.
