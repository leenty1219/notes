---
title: "custodianName"
path: /documentation/healthkit/hkcdadocument/custodianname
url: https://developer.apple.com/documentation/healthkit/hkcdadocument/custodianname
kind: property
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+"
---

# custodianName

*Instance Property*

The name of the organization responsible for the document.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+

```swift
var custodianName: String { get }
```

## Discussion

Usually, this is the treating institution’s name.

HealthKit automatically extracts the custodian’s name from the CDA’s XML data.

## See Also

### Accessing the Document’s Data

- [`authorName`](authorname.md) — The document’s author.
- [`documentData`](documentdata.md) — The CDA document stored as XML data.
- [`patientName`](patientname.md) — The patient’s name.
- [`title`](title.md) — The document’s title.
