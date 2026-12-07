---
title: "indentationLevel"
path: /documentation/foundation/nspresentationintent/indentationlevel
url: https://developer.apple.com/documentation/foundation/nspresentationintent/indentationlevel
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# indentationLevel

*Instance Property*

The indentation level of the intent.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
@property (readonly) NSInteger indentationLevel;
```

## Discussion

The initial list has an indentation level of `0`. Each time you nest a new list, the indentation level for new list increases by `1`. All elements within the same list have the same indentation level.

## See Also

### Getting list information

- [`ordinal`](ordinal.md) — The number for an item in an ordered list.
