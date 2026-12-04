---
title: "desiredKeys"
path: /documentation/cloudkit/ckfetchrecordchangesoperation/desiredkeys
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordchangesoperation/desiredkeys
kind: property
module: CloudKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)"
---

# desiredKeys

*Instance Property*

The fields to fetch for the requested records.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)

```swift
var desiredKeys: [String]? { get set }
```

## Discussion

Use this property to limit the amount of data that the system retrieves for each record during the fetch operation. This property contains an array of strings, each of which contains the name of a field from the target records. When you retrieve a record, the returned records only include fields with names that match one of the keys in this property. The default value is `nil`, which causes the system to fetch all keys of the record.

Because you can fetch records of different types, configure the array to include the merged set of all field names for the requested records and at least one field name from each record type.

If you intend to specify the desired set of keys, set the value of this property before executing the operation or submitting it to a queue.

## See Also

### Configuring the Fetch Record Changes Operation

- [`recordZoneID`](recordzoneid.md) — The ID of the record zone with the records you want to fetch. *(deprecated)*
- [`previousServerChangeToken`](previousserverchangetoken.md) — The token that identifies the starting point for retrieving changes. *(deprecated)*
- [`resultsLimit`](resultslimit.md) — The maximum number of changed records to report with this operation object. *(deprecated)*
- [`moreComing`](morecoming.md) — A Boolean value that indicates whether more results are available. *(deprecated)*
