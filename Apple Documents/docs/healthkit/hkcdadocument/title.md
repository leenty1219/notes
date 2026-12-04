---
title: "title"
path: /documentation/healthkit/hkcdadocument/title
url: https://developer.apple.com/documentation/healthkit/hkcdadocument/title
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# title

*Instance Property*

The document’s title.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
var title: String { get }
```

## Discussion

HealthKit automatically extracts the document’s title from the CDA’s XML data.

## See Also

### Accessing the Document’s Data

- [`authorName`](authorname.md) — The document’s author.
- [`custodianName`](custodianname.md) — The name of the organization responsible for the document.
- [`documentData`](documentdata.md) — The CDA document stored as XML data.
- [`patientName`](patientname.md) — The patient’s name.
