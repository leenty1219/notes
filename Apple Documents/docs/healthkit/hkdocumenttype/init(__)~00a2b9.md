---
title: "init(_:)"
path: /documentation/healthkit/hkdocumenttype/init(_:)
url: https://developer.apple.com/documentation/healthkit/hkdocumenttype/init(_:)
kind: init
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS, watchOS 8.0+"
---

# init(_:)

*Initializer*

Creates a document type using the provided identifier.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS, watchOS 8.0+

```swift
convenience init(_ identifier: HKDocumentTypeIdentifier)
```

## Parameters

- `identifier`: An identifier that specifies the type of document to store in the sample. For a complete list of document type identifiers, see [`HKDocumentTypeIdentifier`](../hkdocumenttypeidentifier.md).
