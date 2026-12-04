---
title: "recordID"
path: /documentation/cloudkit/ckquerynotification/recordid
url: https://developer.apple.com/documentation/cloudkit/ckquerynotification/recordid
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# recordID

*Instance Property*

The ID of the record that CloudKit creates, updates, or deletes.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var recordID: CKRecord.ID? { get }
```

## Discussion

Use this value to fetch the record.

## See Also

### Getting the Record Information

- [`recordFields`](recordfields.md) — A dictionary of fields that have changes.
