---
title: "fetchRecordZoneChangesCompletionBlock"
path: /documentation/cloudkit/ckfetchrecordzonechangesoperation/fetchrecordzonechangescompletionblock
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonechangesoperation/fetchrecordzonechangescompletionblock
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 15.0), iPadOS 10.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.12+ (deprecated 12.0), tvOS 10.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)"
---

# fetchRecordZoneChangesCompletionBlock

*Instance Property*

The closure to execute when the operation finishes.

**Availability:** iOS 10.0+ (deprecated 15.0), iPadOS 10.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.12+ (deprecated 12.0), tvOS 10.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)

```swift
var fetchRecordZoneChangesCompletionBlock: (((any Error)?) -> Void)? { get set }
```

## Discussion

The closure has no return value and takes the following parameter:

- An error object that contains information about a problem, or `nil` if CloudKit successfully retrieves the record zone changes.

This closure executes only once, and represents your final opportunity to process the results. The closure executes serially with respect to the other closures of the operation.

Set this property before you execute the operation or submit it to a queue.

## See Also

### Processing the Zone Change Operation Results

- [`recordChangedBlock`](recordchangedblock.md) — The closure to execute with the contents of a changed record. *(deprecated)*
- [`recordWithIDWasDeletedBlock`](recordwithidwasdeletedblock-3z14c.md) — The closure to execute when a record no longer exists.
- [`recordZoneChangeTokensUpdatedBlock`](recordzonechangetokensupdatedblock.md) — The closure to execute when the change token updates.
- [`recordZoneFetchCompletionBlock`](recordzonefetchcompletionblock.md) — The closure to execute when a record zone’s fetch finishes. *(deprecated)*
