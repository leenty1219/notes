---
title: "headerLevel"
path: /documentation/foundation/nspresentationintent/headerlevel
url: https://developer.apple.com/documentation/foundation/nspresentationintent/headerlevel
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# headerLevel

*Instance Property*

The level of a header section.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
@property (readonly) NSInteger headerLevel;
```

## Discussion

This value corresponds to the number of hash marks (`#`) associated with the header. If the intent is not a header, the value of this property is `0`.
