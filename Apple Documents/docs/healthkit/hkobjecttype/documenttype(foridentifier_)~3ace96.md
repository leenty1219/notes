---
title: "documentType(forIdentifier:)"
path: /documentation/healthkit/hkobjecttype/documenttype(foridentifier:)
url: https://developer.apple.com/documentation/healthkit/hkobjecttype/documenttype(foridentifier:)
kind: method
module: HealthKit
platforms: "iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 3.0+ (deprecated 27.2)"
---

# documentType(forIdentifier:)

*Type Method*

Returns the shared document type for the provided identifier.

**Availability:** iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 3.0+ (deprecated 27.2)

```swift
class func documentType(forIdentifier identifier: HKDocumentTypeIdentifier) -> HKDocumentType?
```

## Parameters

- `identifier`: A document type identifier. For a list of valid identifiers, see [`HKDocumentTypeIdentifier`](../hkdocumenttypeidentifier.md).

## Return Value

The shared [`HKDocumentType`](../hkdocumenttype.md) instance based on the provided identifier.

## Discussion

This method returns an instance of the [`HKQuantityType`](../hkquantitytype.md) concrete subclass. HealthKit uses document types to manage medical documents. Use document type instances to create document samples that you can save in the HealthKit store. For more information, see [`HKDocumentSample`](../hkdocumentsample.md).

## See Also

### Creating document types

- [`HKDocumentTypeIdentifier`](../hkdocumenttypeidentifier.md) — The identifiers for documents.
