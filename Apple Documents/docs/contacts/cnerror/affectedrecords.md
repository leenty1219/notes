---
title: "affectedRecords"
path: /documentation/contacts/cnerror/affectedrecords
url: https://developer.apple.com/documentation/contacts/cnerror/affectedrecords
kind: property
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# affectedRecords

*Instance Property*

An array of record objects for which the error applies.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 9.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
var affectedRecords: [AnyObject]? { get }
```

## See Also

### Error details

- [`affectedRecordIdentifiers`](affectedrecordidentifiers.md) — An array of strings that uniquely identify the records affected by the error.
- [`CNError.Code`](code.md) — Error codes that the system may return when you use Contacts framework methods.
- [`keyPaths`](keypaths.md) — An array of key paths associated with the error.
