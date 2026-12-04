---
title: "init()"
path: /documentation/cloudkit/ckfetchrecordsoperation/init()
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordsoperation/init()
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init()

*Initializer*

Creates an empty fetch operation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
init()
```

## Discussion

You must set the [`recordIDs`](recordids.md) property before you execute the operation.

A fetch operation retrieves all of a record’s fields, including any assets that those fields reference. If you want to minimize the amount of data that the operation returns, configure the [`desiredKeys`](desiredkeys-34l1l.md) property with only the keys that contain the values that you have an interest in.

After initializing the operation, you must associate at least one progress handler with the operation (excluding the completion handler) to process the results.

## See Also

### Creating a Record Fetch Operation

- [`init(recordIDs:)`](init(recordids_)~515e6c.md) — Creates a fetch operation for retrieving the records with the specified IDs.
