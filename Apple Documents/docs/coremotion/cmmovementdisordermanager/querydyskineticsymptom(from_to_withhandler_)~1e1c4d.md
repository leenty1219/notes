---
title: "queryDyskineticSymptom(from:to:withHandler:)"
path: /documentation/coremotion/cmmovementdisordermanager/querydyskineticsymptom(from:to:withhandler:)
url: https://developer.apple.com/documentation/coremotion/cmmovementdisordermanager/querydyskineticsymptom(from:to:withhandler:)
kind: method
module: Core Motion
platforms: "watchOS 5.0+"
---

# queryDyskineticSymptom(from:to:withHandler:)

*Instance Method*

Query for dyskinetic symptoms from the provided time interval.

**Availability:** watchOS 5.0+

```swift
func queryDyskineticSymptom(from fromDate: Date, to toDate: Date, withHandler handler: @escaping CMDyskineticSymptomResultHandler)
```

## Parameters

- `fromDate`: The start date and time of the query. The start must be within the last seven days.
- `toDate`: The end date and time of the query. The end must be within the last seven days, and must be after the start date.
- `handler`: A block for handling the dyskinetic symptom results returned by the query.

## Discussion

Use this method to asynchronously query for dyskinetic symptoms recorded by the [`monitorKinesias(forDuration:)`](monitorkinesias(forduration_)~aea493.md) method. The movement disorder manager keeps dyskinetic symptom results for only seven days after the time of recording.

After the manager retrieves the queried results, it calls your handler block from an anonymous background queue. Provide a completion handler to access and process these results.

## See Also

### Related Documentation

- [`monitorKinesias(forDuration:)`](monitorkinesias(forduration_)~aea493.md) — Calculate and store tremor and dyskinetic symptom results for the duration of the specified time interval.

### Querying for Movement Disorders

- [`queryTremor(from:to:withHandler:)`](querytremor(from_to_withhandler_)~eea623.md) — Query for tremor results from the provided time interval.
- [`CMTremorResultHandler`](../cmtremorresulthandler.md) — A completion handler for accessing and processing tremor results.
- [`CMDyskineticSymptomResultHandler`](../cmdyskineticsymptomresulthandler.md) — A completion handler for processing dyskinetic symptom results.
- [`lastProcessedDate()`](lastprocesseddate().md) — Returns the date of the most recently calculated results.
