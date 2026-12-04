---
title: "perform(_:inZoneWith:)"
path: /documentation/cloudkit/ckdatabase/perform(_:inzonewith:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/perform(_:inzonewith:)
kind: method
module: CloudKit
platforms: "iOS 15.0+ (deprecated 15.0), iPadOS 15.0+ (deprecated 15.0), Mac Catalyst 15.0+ (deprecated 15.0), macOS 12.0+ (deprecated 12.0), tvOS 15.0+ (deprecated 15.0), visionOS, watchOS 8.0+ (deprecated 8.0)"
---

# perform(_:inZoneWith:)

*Instance Method*

Searches for records matching a predicate in the specified record zone.

**Availability:** iOS 15.0+ (deprecated 15.0), iPadOS 15.0+ (deprecated 15.0), Mac Catalyst 15.0+ (deprecated 15.0), macOS 12.0+ (deprecated 12.0), tvOS 15.0+ (deprecated 15.0), visionOS, watchOS 8.0+ (deprecated 8.0)

```swift
func perform(_ query: CKQuery, inZoneWith zoneID: CKRecordZone.ID?) async throws -> [CKRecord]
```

## Parameters

- `query`: The query that contains the search parameters. For more information, see [`CKQuery`](../ckquery.md).
- `zoneID`: The identifier of the record zone to search. If you’re searching a shared database, provide a record zone identifier; otherwise, you can specify `nil` to search all record zones in the database.

## Return Value

The records that match the specified query.

## Discussion

For information on a more convenient way to search a database, see [`records(matching:inZoneWith:desiredKeys:resultsLimit:)`](records(matching_inzonewith_desiredkeys_resultslimit_)~f36539.md).
