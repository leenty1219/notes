---
title: "records(continuingMatchFrom:desiredKeys:resultsLimit:)"
path: /documentation/cloudkit/ckdatabase/records(continuingmatchfrom:desiredkeys:resultslimit:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/records(continuingmatchfrom:desiredkeys:resultslimit:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# records(continuingMatchFrom:desiredKeys:resultsLimit:)

*Instance Method*

Retrieves the next batch of records from an existing search and returns them to an awaiting caller.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func records(continuingMatchFrom queryCursor: CKQueryOperation.Cursor, desiredKeys: [CKRecord.FieldKey]? = nil, resultsLimit: Int = CKQueryOperation.maximumResults) async throws -> (matchResults: [(CKRecord.ID, Result<CKRecord, any Error>)], queryCursor: CKQueryOperation.Cursor?)
```

## Parameters

- `queryCursor`: The cursor that identifies, within the full search results, the location of the next subset of results to retrieve.
- `desiredKeys`: The fields to include on each fetched record. To include all fields, specify `nil`; to fetch only system fields, specify an empty array.
- `resultsLimit`: The maximum number of records to return in a single set of results.

## Return Value

A tuple with the following named elements:

- **`matchResults`**: An array of tuples. Each tuple includes a record identifier and a [`Result`](../../swift/result.md) that contains either the corresponding matched record, or an error that describes why CloudKit can’t provide that record. For example, if CloudKit fails to materialize an asset field, it returns an error instead of a partial record. CloudKit sorts the array according to the query’s sort descriptors.
- **`queryCursor`**: A cursor if the number of results exceeds `resultsLimit`; otherwise, `nil`.

## Discussion

If you specify `resultsLimit` and the number of matched records exceeds that value, this method returns only that number of records and a *cursor* — an object that marks a specific location in the full search results. To retrieve the next subset of search results, execute this method again and pass the returned cursor from previous execution. This method throws an error if the request fails, such as when the network is unavailable or the device doesn’t have an active iCloud account; otherwise, the returned tuple includes any individual record errors.

For information on a more configurable way to search a database, see [`CKQueryOperation`](../ckqueryoperation.md).

## See Also

### Querying Records

- [`records(matching:inZoneWith:desiredKeys:resultsLimit:)`](records(matching_inzonewith_desiredkeys_resultslimit_)~f36539.md) — Searches for records that match a predicate and returns them to an awaiting caller.
- [`fetch(withQuery:inZoneWith:desiredKeys:resultsLimit:completionHandler:)`](fetch(withquery_inzonewith_desiredkeys_resultslimit_completionhandler_)~7d406f.md) — Searches for records that match a predicate and delivers them to a completion handler.
- [`fetch(withCursor:desiredKeys:resultsLimit:completionHandler:)`](fetch(withcursor_desiredkeys_resultslimit_completionhandler_)~eae11a.md) — Retrieves the next batch of records from an existing search and delivers them to a completion handler.
- [`perform(_:inZoneWith:completionHandler:)`](perform(__inzonewith_completionhandler_)~cde7a1.md) — Searches for records matching a predicate in the specified record zone. *(deprecated)*
- [`records(matching:inZoneWith:)`](records(matching_inzonewith_)~568dde.md) — Searches for records in the specified record zone and returns them to an awaiting caller. *(deprecated)*
