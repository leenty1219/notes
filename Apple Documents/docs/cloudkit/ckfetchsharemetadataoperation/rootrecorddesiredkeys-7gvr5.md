---
title: "rootRecordDesiredKeys"
path: /documentation/cloudkit/ckfetchsharemetadataoperation/rootrecorddesiredkeys-7gvr5
url: https://developer.apple.com/documentation/cloudkit/ckfetchsharemetadataoperation/rootrecorddesiredkeys-7gvr5
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# rootRecordDesiredKeys

*Instance Property*

The fields to return when fetching the root record.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```occ
@property (nonatomic, copy, nullable) NSArray<NSString *> * rootRecordDesiredKeys;
```

## Discussion

For a shared record hierarchy, and when [`shouldFetchRootRecord`](shouldfetchrootrecord.md) is [`true`](../../swift/true.md), set this property to specify which of the root record’s fields the operation fetches. Use `nil` to fetch the entire record. CloudKit ignores this property for a shared record zone because, unlike a hierarchy, it doesn’t have a nominated root record.

The default value is `nil`.

## See Also

### Configuring the Operation

- [`shareURLs`](shareurls.md) — The URLs of the shares to fetch.
- [`shouldFetchRootRecord`](shouldfetchrootrecord.md) — A Boolean value that indicates whether to retrieve the root record.
