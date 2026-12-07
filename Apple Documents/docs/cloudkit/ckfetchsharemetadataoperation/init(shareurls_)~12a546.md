---
title: "init(shareURLs:)"
path: /documentation/cloudkit/ckfetchsharemetadataoperation/init(shareurls:)
url: https://developer.apple.com/documentation/cloudkit/ckfetchsharemetadataoperation/init(shareurls:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(shareURLs:)

*Initializer*

Creates an operation for fetching the metadata for the specified shares.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(shareURLs: [URL])
```

## Parameters

- `shareURLs`: The URLs of the shares. If you specify `nil`, you must assign a value to the [`shareURLs`](shareurls.md) property before you execute the operation.

## Discussion

After creating the operation, assign a handler to the [`fetchShareMetadataCompletionBlock`](fetchsharemetadatacompletionblock.md) property to process the results.

## See Also

### Creating an Operation

- [`init()`](init().md) — Creates an empty fetch share metadata operation.
