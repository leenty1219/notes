---
title: "perShareCompletionBlock"
path: /documentation/cloudkit/ckacceptsharesoperation/persharecompletionblock
url: https://developer.apple.com/documentation/cloudkit/ckacceptsharesoperation/persharecompletionblock
kind: property
module: CloudKit
platforms: "iOS 10.0+ (deprecated 15.0), iPadOS 10.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.12+ (deprecated 12.0), tvOS 10.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)"
---

# perShareCompletionBlock

*Instance Property*

The block to execute as CloudKit processes individual shares.

**Availability:** iOS 10.0+ (deprecated 15.0), iPadOS 10.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.12+ (deprecated 12.0), tvOS 10.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 8.0)

```swift
var perShareCompletionBlock: ((CKShare.Metadata, CKShare?, (any Error)?) -> Void)? { get set }
```

## Discussion

The closure returns no value and takes the following parameters:

- The share metadata to process.
- The share, or `nil` if CloudKit can’t process the share metadata.
- If CloudKit can’t process the share metadata, this parameter provides information about the failure; otherwise, it’s `nil`.

The operation executes this closure once for each element in the [`shareMetadatas`](sharemetadatas.md) property. Each time the closure executes, it executes serially with respect to the other closures of the operation.

If you intend to use this closure to process results, set it before you execute the operation or submit the operation to a queue.

## See Also

### Processing the Share Accept Results

- [`shareMetadatas`](sharemetadatas.md) — The share metadatas to process.
- [`acceptSharesCompletionBlock`](acceptsharescompletionblock.md) — The closure to execute when the operation finishes. *(deprecated)*
