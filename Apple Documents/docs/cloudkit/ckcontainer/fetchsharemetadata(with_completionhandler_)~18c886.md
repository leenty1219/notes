---
title: "fetchShareMetadata(with:completionHandler:)"
path: /documentation/cloudkit/ckcontainer/fetchsharemetadata(with:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/fetchsharemetadata(with:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# fetchShareMetadata(with:completionHandler:)

*Instance Method*

Fetches the share metadata for the specified share URL.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func fetchShareMetadata(with url: URL, completionHandler: @escaping @Sendable (CKShare.Metadata?, (any Error)?) -> Void)
```

## Parameters

- `url`: The share URL that CloudKit uses to locate the metadata.
- `completionHandler`: The handler to execute with the fetch results.

## Discussion

The closure doesn’t return a value and takes the following parameters:

- The share metadata, or `nil` if CloudKit can’t find the metadata.
- An error if a problem occurs, or `nil` if CloudKit successfully retrieves the metadata.

## See Also

### Accessing Container Metadata

- [`accept(_:completionHandler:)`](accept(__completionhandler_)-949ea~d8dceb.md) — Accepts the specified share metadata.
- [`CKAccountChanged`](../../foundation/nsnotification/name-swift.struct/ckaccountchanged.md) — A notification that a container posts when the status of an iCloud account changes.
