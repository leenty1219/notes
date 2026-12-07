---
title: "ordinal"
path: /documentation/foundation/nspresentationintent/ordinal
url: https://developer.apple.com/documentation/foundation/nspresentationintent/ordinal
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ordinal

*Instance Property*

The number for an item in an ordered list.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
@property (readonly) NSInteger ordinal;
```

## Discussion

If the intent is not a list, the value of this property is `0`.

## See Also

### Getting list information

- [`indentationLevel`](indentationlevel.md) — The indentation level of the intent.
