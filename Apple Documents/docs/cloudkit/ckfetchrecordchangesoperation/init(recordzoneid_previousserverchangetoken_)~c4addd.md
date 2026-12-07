---
title: "init(recordZoneID:previousServerChangeToken:)"
path: /documentation/cloudkit/ckfetchrecordchangesoperation/init(recordzoneid:previousserverchangetoken:)
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordchangesoperation/init(recordzoneid:previousserverchangetoken:)
kind: init
module: CloudKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)"
---

# init(recordZoneID:previousServerChangeToken:)

*Initializer*

Creates an operation for fetching changes in the specified record zone.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)

```swift
convenience init(recordZoneID: CKRecordZone.ID, previousServerChangeToken: CKServerChangeToken?)
```

## Parameters

- `recordZoneID`: The zone that contains the records you want to fetch. You can fetch changes in a custom zone. CloudKit doesn’t support syncing the default zone.
- `previousServerChangeToken`: The change token from a previous fetch operation. This is the token that the system passes to your [`fetchRecordChangesCompletionBlock`](fetchrecordchangescompletionblock.md) handler during a previous fetch operation. Use this token to limit the returned data to only those changes that occur after that fetch request. If you specify `nil` for this parameter, the operation object fetches all records and their contents.

## Return Value

An initialized operation object.

## Discussion

When initializing the operation object, use the token from a previous fetch request if you have one. You can archive tokens and write them to disk for later use.

The returned operation object retrieves all changed fields of the record, including any assets in those fields. If you want to minimize the amount of data that returns even further, configure the [`desiredKeys`](desiredkeys.md) property with the subset of keys that have values you want to fetch.

After initializing the operation, associate at least one progress block with the operation object (excluding the completion block) to process the results.

## See Also

### Creating the Fetch Record Changes Operation

- [`init()`](init().md) — Creates an empty fetch record changes operation. *(deprecated)*
