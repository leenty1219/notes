---
title: "fetch(withQuery:inZoneWith:desiredKeys:resultsLimit:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/fetch(withquery:inzonewith:desiredkeys:resultslimit:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/fetch(withquery:inzonewith:desiredkeys:resultslimit:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# fetch(withQuery:inZoneWith:desiredKeys:resultsLimit:completionHandler:)

*Instance Method*

Searches for records that match a predicate and delivers them to a completion handler.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
@preconcurrency func fetch(withQuery query: CKQuery, inZoneWith zoneID: CKRecordZone.ID? = nil, desiredKeys: [CKRecord.FieldKey]? = nil, resultsLimit: Int = CKQueryOperation.maximumResults, completionHandler: @escaping @Sendable (Result<(matchResults: [(CKRecord.ID, Result<CKRecord, any Error>)], queryCursor: CKQueryOperation.Cursor?), any Error>) -> Void)
```

## Parameters

- `query`: The query that contains the search parameters. For more information, see [`CKQuery`](../ckquery.md).
- `zoneID`: The identifier of the record zone to search. If you’re searching a shared database, provide a record zone identifier; otherwise, you can specify `nil` to search all record zones in the database.
- `desiredKeys`: The fields to include on each fetched record. To include all fields, specify `nil`; to fetch only system fields, specify an empty array.
- `resultsLimit`: The maximum number of records to return in a single set of results.
- `completionHandler`: The closure to execute with the search results.

## Discussion

The completion handler takes a single [`Result`](../../swift/result.md) parameter that contains either a tuple, or an error if the request fails. For example, when the network is unavailable or the device doesn’t have an active iCloud account.

When present, the tuple contains the following named elements:

- **`matchResults`**: An array of tuples. Each tuple includes a record identifier and a [`Result`](../../swift/result.md) that contains either the corresponding matched record, or an error that describes why CloudKit can’t provide that record. For example, if CloudKit fails to materialize an asset field, it returns an error instead of a partial record. CloudKit sorts the array according to the query’s sort descriptors.
- **`queryCursor`**: A cursor if the number of results exceeds `resultsLimit`; otherwise, `nil`.

If you specify `resultsLimit` and the number of matched records exceeds that value, CloudKit provides only that number of records and a *cursor* — an object that marks a specific location in the full search results. To retrieve the next subset of search results, pass that cursor to the [`fetch(withCursor:desiredKeys:resultsLimit:completionHandler:)`](fetch(withcursor_desiredkeys_resultslimit_completionhandler_)~eae11a.md) method.

For information on a more configurable way to search a database, see [`CKQueryOperation`](../ckqueryoperation.md).

## See Also

### Querying Records

- [`records(matching:inZoneWith:desiredKeys:resultsLimit:)`](records(matching_inzonewith_desiredkeys_resultslimit_)~f36539.md) — Searches for records that match a predicate and returns them to an awaiting caller.
- [`records(continuingMatchFrom:desiredKeys:resultsLimit:)`](records(continuingmatchfrom_desiredkeys_resultslimit_)~881c73.md) — Retrieves the next batch of records from an existing search and returns them to an awaiting caller.
- [`fetch(withCursor:desiredKeys:resultsLimit:completionHandler:)`](fetch(withcursor_desiredkeys_resultslimit_completionhandler_)~eae11a.md) — Retrieves the next batch of records from an existing search and delivers them to a completion handler.
- [`perform(_:inZoneWith:completionHandler:)`](perform(__inzonewith_completionhandler_)~cde7a1.md) — Searches for records matching a predicate in the specified record zone. *(deprecated)*
- [`records(matching:inZoneWith:)`](records(matching_inzonewith_)~568dde.md) — Searches for records in the specified record zone and returns them to an awaiting caller. *(deprecated)*
