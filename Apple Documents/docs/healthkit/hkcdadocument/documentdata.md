---
title: "documentData"
path: /documentation/healthkit/hkcdadocument/documentdata
url: https://developer.apple.com/documentation/healthkit/hkcdadocument/documentdata
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# documentData

*Instance Property*

The CDA document stored as XML data.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
var documentData: Data? { get }
```

## Discussion

The CDA document’s XML format is specified by the [Clinical Document Architecture, R2](http://www.hl7.org/implement/standards/product_brief.cfm?product_id=7) standard. .

When using an [`HKDocumentQuery`](../hkdocumentquery.md) object to retrieve documents from the HealthKit store, if the query’s [`includeDocumentData`](../hkdocumentquery/includedocumentdata.md) property is set to [`false`](../../swift/false.md), the retrieved documents will have `nil`-valued `documentData` properties.

## See Also

### Accessing the Document’s Data

- [`authorName`](authorname.md) — The document’s author.
- [`custodianName`](custodianname.md) — The name of the organization responsible for the document.
- [`patientName`](patientname.md) — The patient’s name.
- [`title`](title.md) — The document’s title.
