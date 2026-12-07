---
title: "size"
path: /documentation/healthkit/hkattachment/size
url: https://developer.apple.com/documentation/healthkit/hkattachment/size
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# size

*Instance Property*

The attachment’s size (in bytes).

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
var size: Int { get }
```

## See Also

### Accessing attachment data

- [`name`](name.md) — The name of the attached file.
- [`identifier`](identifier.md) — The universally unique identifier for the attached file.
- [`contentType`](contenttype.md) — The type of data stored in the attached file.
- [`creationDate`](creationdate.md) — The attachment’s creation date.
- [`metadata`](metadata.md) — Additional data associated with the attachment in the HealthKit store.
- [`HKAttachment.AsyncBytes`](asyncbytes.md) — An asynchronous sequence that returns the attached file as a series of bytes.
