---
title: "CMTagCompare"
path: /documentation/coremedia/cmtagcompare
url: https://developer.apple.com/documentation/coremedia/cmtagcompare
kind: func
module: Core Media
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMTagCompare

*Function*

Compares two tags in terms of partial equality.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
extern CFComparisonResult CMTagCompare(CMTag tag1, CMTag tag2);
```

## See Also

### Comparison and Equality

- [`CMTagEqualToTag`](cmtagequaltotag.md) — Compares two tags for strict equality.
- [`CMTagCategoryEqualToTagCategory`](cmtagcategoryequaltotagcategory.md) — Compares two tags’s categories for equality.
- [`CMTagCategoryValueEqualToValue`](cmtagcategoryvalueequaltovalue.md) — Compares two tags’s values for equality.
- [`CMTagHash`](cmtaghash.md) — Generates a hash identifier for a tag.
