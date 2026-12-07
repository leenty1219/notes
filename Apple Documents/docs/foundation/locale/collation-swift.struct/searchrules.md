---
title: "searchRules"
path: /documentation/foundation/locale/collation-swift.struct/searchrules
url: https://developer.apple.com/documentation/foundation/locale/collation-swift.struct/searchrules
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# searchRules

*Type Property*

A collation used for string search.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static let searchRules: Locale.Collation
```

## Discussion

Use this collation only for determining whether to consider two strings as equivalent. Using this collation may modify the string for search purposes. For example, this colloation supresses the contractions in Thai and Lao.

Don’t use this collation to determine the relative order of two strings.

## See Also

### Using special-purpose collations

- [`standard`](standard.md) — A collation that provides the default ordering for each language.
