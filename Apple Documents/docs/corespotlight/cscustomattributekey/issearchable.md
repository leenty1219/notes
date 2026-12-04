---
title: "isSearchable"
path: /documentation/corespotlight/cscustomattributekey/issearchable
url: https://developer.apple.com/documentation/corespotlight/cscustomattributekey/issearchable
kind: property
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# isSearchable

*Instance Property*

A Boolean value that indicates if the custom attribute can be specified as a search term.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
var isSearchable: Bool { get }
```

## Discussion

The default value of this property is `true`.

## See Also

### Getting the attribute details

- [`keyName`](keyname.md) — The name of the custom attribute key.
- [`isMultiValued`](ismultivalued.md) — A Boolean value that indicates if the custom attribute is likely to have multiple values, such as arrays, associated with it.
- [`isSearchableByDefault`](issearchablebydefault.md) — A Boolean value that indicates if the custom attribute should be searchable by default.
- [`isUnique`](isunique.md) — A Boolean value that indicates if duplicate custom attribute values should be treated as the same value to save storage space.
