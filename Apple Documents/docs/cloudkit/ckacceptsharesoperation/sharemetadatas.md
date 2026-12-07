---
title: "shareMetadatas"
path: /documentation/cloudkit/ckacceptsharesoperation/sharemetadatas
url: https://developer.apple.com/documentation/cloudkit/ckacceptsharesoperation/sharemetadatas
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# shareMetadatas

*Instance Property*

The share metadatas to process.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var shareMetadatas: [CKShare.Metadata]? { get set }
```

## Discussion

Use this property to view or change the metadata of the shares you want to process. If you intend to specify or change the value of this property, do so before you execute the operation or submit it to a queue.

## See Also

### Processing the Share Accept Results

- [`perShareCompletionBlock`](persharecompletionblock.md) — The block to execute as CloudKit processes individual shares. *(deprecated)*
- [`acceptSharesCompletionBlock`](acceptsharescompletionblock.md) — The closure to execute when the operation finishes. *(deprecated)*
