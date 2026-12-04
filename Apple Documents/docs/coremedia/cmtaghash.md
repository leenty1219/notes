---
title: "CMTagHash"
path: /documentation/coremedia/cmtaghash
url: https://developer.apple.com/documentation/coremedia/cmtaghash
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTagHash

*Function*

Generates a hash identifier for a tag.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CFHashCode CMTagHash(CMTag tag);
```

## See Also

### Comparison and Equality

- [`CMTagEqualToTag`](cmtagequaltotag.md) — Compares two tags for strict equality.
- [`CMTagCompare`](cmtagcompare.md) — Compares two tags in terms of partial equality.
- [`CMTagCategoryEqualToTagCategory`](cmtagcategoryequaltotagcategory.md) — Compares two tags’s categories for equality.
- [`CMTagCategoryValueEqualToValue`](cmtagcategoryvalueequaltovalue.md) — Compares two tags’s values for equality.
