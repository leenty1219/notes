---
title: "perform(_:inZoneWith:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/perform(_:inzonewith:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/perform(_:inzonewith:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 8.0+ (deprecated 15.0), iPadOS 8.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.10+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)"
---

# perform(_:inZoneWith:completionHandler:)

*Instance Method*

Searches for records matching a predicate in the specified record zone.

**Availability:** iOS 8.0+ (deprecated 15.0), iPadOS 8.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.10+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)

```swift
func perform(_ query: CKQuery, inZoneWith zoneID: CKRecordZone.ID?, completionHandler: @escaping @Sendable ([CKRecord]?, (any Error)?) -> Void)
```

## Parameters

- `query`: The query that contains the search parameters. For more information, see [`CKQuery`](../ckquery.md).
- `zoneID`: The identifier of the record zone to search. If you’re searching a shared database, provide a record zone identifier; otherwise, you can specify `nil` to search all record zones in the database.
- `completionHandler`: The closure to execute with the search results.

## Discussion

The completion handler takes the following parameters:

- The records that match the specified query, or `nil` if there’s an error.
- An error if a problem occurs, or `nil` if CloudKit completes the search successfully.

For information on a more convenient way to search a database, see [`records(matching:inZoneWith:desiredKeys:resultsLimit:)`](records(matching_inzonewith_desiredkeys_resultslimit_)~f36539.md).

## See Also

### Querying Records

- [`records(matching:inZoneWith:desiredKeys:resultsLimit:)`](records(matching_inzonewith_desiredkeys_resultslimit_)~f36539.md) — Searches for records that match a predicate and returns them to an awaiting caller.
- [`records(continuingMatchFrom:desiredKeys:resultsLimit:)`](records(continuingmatchfrom_desiredkeys_resultslimit_)~881c73.md) — Retrieves the next batch of records from an existing search and returns them to an awaiting caller.
- [`fetch(withQuery:inZoneWith:desiredKeys:resultsLimit:completionHandler:)`](fetch(withquery_inzonewith_desiredkeys_resultslimit_completionhandler_)~7d406f.md) — Searches for records that match a predicate and delivers them to a completion handler.
- [`fetch(withCursor:desiredKeys:resultsLimit:completionHandler:)`](fetch(withcursor_desiredkeys_resultslimit_completionhandler_)~eae11a.md) — Retrieves the next batch of records from an existing search and delivers them to a completion handler.
- [`records(matching:inZoneWith:)`](records(matching_inzonewith_)~568dde.md) — Searches for records in the specified record zone and returns them to an awaiting caller. *(deprecated)*
