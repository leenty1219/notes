---
title: "CMDyskineticSymptomResultHandler"
path: /documentation/coremotion/cmdyskineticsymptomresulthandler
url: https://developer.apple.com/documentation/coremotion/cmdyskineticsymptomresulthandler
kind: typealias
module: Core Motion
platforms: "watchOS 5.0+"
---

# CMDyskineticSymptomResultHandler

*Type Alias*

A completion handler for processing dyskinetic symptom results.

**Availability:** watchOS 5.0+

```swift
typealias CMDyskineticSymptomResultHandler = ([CMDyskineticSymptomResult], (any Error)?) -> Void
```

## Parameters

- `dyskineticSymptomResult`: An array of dyskinetic symptom results found by the query.
- `error`: If an error occurred, this parameter contains information about the error; otherwise it is `nil`.

## See Also

### Querying for Movement Disorders

- [`queryTremor(from:to:withHandler:)`](cmmovementdisordermanager/querytremor(from_to_withhandler_)~eea623.md) — Query for tremor results from the provided time interval.
- [`CMTremorResultHandler`](cmtremorresulthandler.md) — A completion handler for accessing and processing tremor results.
- [`queryDyskineticSymptom(from:to:withHandler:)`](cmmovementdisordermanager/querydyskineticsymptom(from_to_withhandler_)~1e1c4d.md) — Query for dyskinetic symptoms from the provided time interval.
- [`lastProcessedDate()`](cmmovementdisordermanager/lastprocesseddate().md) — Returns the date of the most recently calculated results.
