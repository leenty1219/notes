---
title: "fetch(withRecordID:completionHandler:)"
path: /documentation/cloudkit/ckdatabase/fetch(withrecordid:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/fetch(withrecordid:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# fetch(withRecordID:completionHandler:)

*Instance Method*

Fetches a specific record.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func fetch(withRecordID recordID: CKRecord.ID, completionHandler: @escaping @Sendable (CKRecord?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func fetch(withRecordID recordID: CKRecord.ID) async throws -> CKRecord
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `recordID`: The identifier of the record to fetch.
- `completionHandler`: The closure to execute with the fetch results.

## Discussion

The completion handler takes the following parameters:

- The requested record, or `nil` if CloudKit can’t provide that record.
- An error if a problem occurs, or `nil` if the fetch completes successfully.

For information on a more convenient way to fetch specific records, see [`records(for:desiredKeys:)`](records(for_desiredkeys_)~97c1e5.md).

## See Also

### Fetching Records

- [`records(for:desiredKeys:)`](records(for_desiredkeys_)~97c1e5.md) — Fetches the specified records and returns them to an awaiting caller.
- [`fetch(withRecordIDs:desiredKeys:completionHandler:)`](fetch(withrecordids_desiredkeys_completionhandler_)~85e066.md) — Fetches the specified records and delivers them to a completion handler.
