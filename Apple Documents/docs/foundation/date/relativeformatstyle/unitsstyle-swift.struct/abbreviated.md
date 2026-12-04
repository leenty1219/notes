---
title: "abbreviated"
path: /documentation/foundation/date/relativeformatstyle/unitsstyle-swift.struct/abbreviated
url: https://developer.apple.com/documentation/foundation/date/relativeformatstyle/unitsstyle-swift.struct/abbreviated
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# abbreviated

*Type Property*

A style that uses abbreviated units, such as “2 mo. ago”.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var abbreviated: Date.RelativeFormatStyle.UnitsStyle { get }
```

## Discussion

This style may give different results in languages other than English.

## See Also

### Modifying a Relative Date Format Units Style

- [`narrow`](narrow.md) — A style that uses the shortest units, such as “2 mo. ago”.
- [`spellOut`](spellout.md) — A style that spells out units, such as “two months ago”.
- [`wide`](wide.md) — A style that uses full representation of units, such as “2 months ago”.
