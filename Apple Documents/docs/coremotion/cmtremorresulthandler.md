---
title: "CMTremorResultHandler"
path: /documentation/coremotion/cmtremorresulthandler
url: https://developer.apple.com/documentation/coremotion/cmtremorresulthandler
kind: typealias
module: Core Motion
platforms: "watchOS 5.0+"
---

# CMTremorResultHandler

*Type Alias*

A completion handler for accessing and processing tremor results.

**Availability:** watchOS 5.0+

```swift
typealias CMTremorResultHandler = ([CMTremorResult], (any Error)?) -> Void
```

## Parameters

- `tremorResult`: An array of tremor results found by the query.
- `error`: If an error occurred, this parameter contains information about the error; otherwise it is `nil`.

## See Also

### Querying for Movement Disorders

- [`queryTremor(from:to:withHandler:)`](cmmovementdisordermanager/querytremor(from_to_withhandler_)~eea623.md) — Query for tremor results from the provided time interval.
- [`queryDyskineticSymptom(from:to:withHandler:)`](cmmovementdisordermanager/querydyskineticsymptom(from_to_withhandler_)~1e1c4d.md) — Query for dyskinetic symptoms from the provided time interval.
- [`CMDyskineticSymptomResultHandler`](cmdyskineticsymptomresulthandler.md) — A completion handler for processing dyskinetic symptom results.
- [`lastProcessedDate()`](cmmovementdisordermanager/lastprocesseddate().md) — Returns the date of the most recently calculated results.
