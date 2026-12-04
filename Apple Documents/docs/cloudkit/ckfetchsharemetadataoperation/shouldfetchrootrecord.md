---
title: "shouldFetchRootRecord"
path: /documentation/cloudkit/ckfetchsharemetadataoperation/shouldfetchrootrecord
url: https://developer.apple.com/documentation/cloudkit/ckfetchsharemetadataoperation/shouldfetchrootrecord
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# shouldFetchRootRecord

*Instance Property*

A Boolean value that indicates whether to retrieve the root record.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var shouldFetchRootRecord: Bool { get set }
```

## Discussion

For a shared record hierarchy, set this property to [`true`](../../swift/true.md) to include the root record in the fetched share metadata. CloudKit ignores this property for a shared record zone because, unlike a shared record hierarchy, it doesn’t have a nominated root record.

The default value is [`false`](../../swift/false.md).

## See Also

### Configuring the Operation

- [`shareURLs`](shareurls.md) — The URLs of the shares to fetch.
