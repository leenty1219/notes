---
title: "authorName"
path: /documentation/healthkit/hkcdadocument/authorname
url: https://developer.apple.com/documentation/healthkit/hkcdadocument/authorname
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# authorName

*Instance Property*

The document’s author.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
var authorName: String { get }
```

## Discussion

Usually, this is the treating physician’s name.

HealthKit automatically extracts the author’s name from the CDA’s XML data.

## See Also

### Accessing the Document’s Data

- [`custodianName`](custodianname.md) — The name of the organization responsible for the document.
- [`documentData`](documentdata.md) — The CDA document stored as XML data.
- [`patientName`](patientname.md) — The patient’s name.
- [`title`](title.md) — The document’s title.
