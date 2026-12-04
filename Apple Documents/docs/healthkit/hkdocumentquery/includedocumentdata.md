---
title: "includeDocumentData"
path: /documentation/healthkit/hkdocumentquery/includedocumentdata
url: https://developer.apple.com/documentation/healthkit/hkdocumentquery/includedocumentdata
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# includeDocumentData

*Instance Property*

A Boolean value that indicates whether the sample includes the full document’s data.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
var includeDocumentData: Bool { get }
```

## Discussion

This property contains the value passed to the [`init(documentType:predicate:limit:sortDescriptors:includeDocumentData:resultsHandler:)`](init(documenttype_predicate_limit_sortdescriptors_includedocumentdata_resultshandler_)~c1a543.md) method’s `includeDocumentData` parameter.

## See Also

### Accessing the Document Query’s Properties

- [`limit`](limit.md) — The maximum number of documents the receiver will return upon completion.
- [`sortDescriptors`](sortdescriptors.md) — An array of sort descriptors that specify the order of the results returned by this query.
