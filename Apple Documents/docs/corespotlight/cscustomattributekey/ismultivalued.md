---
title: "isMultiValued"
path: /documentation/corespotlight/cscustomattributekey/ismultivalued
url: https://developer.apple.com/documentation/corespotlight/cscustomattributekey/ismultivalued
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# isMultiValued

*Instance Property*

A Boolean value that indicates if the custom attribute is likely to have multiple values, such as arrays, associated with it.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var isMultiValued: Bool { get }
```

## Discussion

The default value of this property is `false`.

## See Also

### Getting the attribute details

- [`keyName`](keyname.md) — The name of the custom attribute key.
- [`isSearchable`](issearchable.md) — A Boolean value that indicates if the custom attribute can be specified as a search term.
- [`isSearchableByDefault`](issearchablebydefault.md) — A Boolean value that indicates if the custom attribute should be searchable by default.
- [`isUnique`](isunique.md) — A Boolean value that indicates if duplicate custom attribute values should be treated as the same value to save storage space.
