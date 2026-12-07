---
title: "lastProcessedDate()"
path: /documentation/coremotion/cmmovementdisordermanager/lastprocesseddate()
url: https://developer.apple.com/documentation/coremotion/cmmovementdisordermanager/lastprocesseddate()
kind: method
module: Core Motion
platforms: "watchOS 5.0+"
---

# lastProcessedDate()

*Instance Method*

Returns the date of the most recently calculated results.

**Availability:** watchOS 5.0+

```swift
func lastProcessedDate() -> Date?
```

## Return Value

The date of the most recently calculated results, or `nil` if no results are available.

## Discussion

Because the manager processes results in batches, data may not be available immediately.  Use this method to determine the end date for the currently processed data. Additional data will continue to become available, until the manager processes everything up to the monitor expiration date.

This method returns `nil` if you have not yet begun monitoring the user, or if the manager has not yet processed any data.

## See Also

### Querying for Movement Disorders

- [`queryTremor(from:to:withHandler:)`](querytremor(from_to_withhandler_)~eea623.md) — Query for tremor results from the provided time interval.
- [`CMTremorResultHandler`](../cmtremorresulthandler.md) — A completion handler for accessing and processing tremor results.
- [`queryDyskineticSymptom(from:to:withHandler:)`](querydyskineticsymptom(from_to_withhandler_)~1e1c4d.md) — Query for dyskinetic symptoms from the provided time interval.
- [`CMDyskineticSymptomResultHandler`](../cmdyskineticsymptomresulthandler.md) — A completion handler for processing dyskinetic symptom results.
