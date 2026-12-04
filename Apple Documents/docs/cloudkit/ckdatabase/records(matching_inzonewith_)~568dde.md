---
title: "records(matching:inZoneWith:)"
path: /documentation/cloudkit/ckdatabase/records(matching:inzonewith:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/records(matching:inzonewith:)
kind: method
module: CloudKit
platforms: "iOS 15.0+ (deprecated 15.0), iPadOS 15.0+ (deprecated 15.0), Mac Catalyst 15.0+ (deprecated 15.0), macOS 12.0+ (deprecated 12.0), tvOS 15.0+ (deprecated 15.0), visionOS, watchOS 8.0+ (deprecated 8.0)"
---

# records(matching:inZoneWith:)

*Instance Method*

Searches for records in the specified record zone and returns them to an awaiting caller.

**Availability:** iOS 15.0+ (deprecated 15.0), iPadOS 15.0+ (deprecated 15.0), Mac Catalyst 15.0+ (deprecated 15.0), macOS 12.0+ (deprecated 12.0), tvOS 15.0+ (deprecated 15.0), visionOS, watchOS 8.0+ (deprecated 8.0)

```swift
func records(matching query: CKQuery, inZoneWith zoneID: CKRecordZone.ID?) async throws -> [CKRecord]
```

## Parameters

- `query`: The query that contains the search parameters. For more information, see [`CKQuery`](../ckquery.md).
- `zoneID`: The identifier of the record zone to search. If you’re searching a shared database, provide a record zone identifier; otherwise, you can specify `nil` to search all record zones in the database.

## Return Value

An array of records that match the specified query.

## Discussion

For information on a more configurable way to search a database, see [`CKQueryOperation`](../ckqueryoperation.md).

## See Also

### Querying Records

- [`records(matching:inZoneWith:desiredKeys:resultsLimit:)`](records(matching_inzonewith_desiredkeys_resultslimit_)~f36539.md) — Searches for records that match a predicate and returns them to an awaiting caller.
- [`records(continuingMatchFrom:desiredKeys:resultsLimit:)`](records(continuingmatchfrom_desiredkeys_resultslimit_)~881c73.md) — Retrieves the next batch of records from an existing search and returns them to an awaiting caller.
- [`fetch(withQuery:inZoneWith:desiredKeys:resultsLimit:completionHandler:)`](fetch(withquery_inzonewith_desiredkeys_resultslimit_completionhandler_)~7d406f.md) — Searches for records that match a predicate and delivers them to a completion handler.
- [`fetch(withCursor:desiredKeys:resultsLimit:completionHandler:)`](fetch(withcursor_desiredkeys_resultslimit_completionhandler_)~eae11a.md) — Retrieves the next batch of records from an existing search and delivers them to a completion handler.
- [`perform(_:inZoneWith:completionHandler:)`](perform(__inzonewith_completionhandler_)~cde7a1.md) — Searches for records matching a predicate in the specified record zone. *(deprecated)*
