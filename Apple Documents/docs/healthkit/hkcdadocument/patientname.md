---
title: "patientName"
path: /documentation/healthkit/hkcdadocument/patientname
url: https://developer.apple.com/documentation/healthkit/hkcdadocument/patientname
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# patientName

*Instance Property*

The patient’s name.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
var patientName: String { get }
```

## Discussion

HealthKit automatically extracts the patient’s name from the CDA’s XML data.

## See Also

### Accessing the Document’s Data

- [`authorName`](authorname.md) — The document’s author.
- [`custodianName`](custodianname.md) — The name of the organization responsible for the document.
- [`documentData`](documentdata.md) — The CDA document stored as XML data.
- [`title`](title.md) — The document’s title.
