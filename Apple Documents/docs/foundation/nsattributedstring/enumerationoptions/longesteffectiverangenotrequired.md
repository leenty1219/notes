---
title: "longestEffectiveRangeNotRequired"
path: /documentation/foundation/nsattributedstring/enumerationoptions/longesteffectiverangenotrequired
url: https://developer.apple.com/documentation/foundation/nsattributedstring/enumerationoptions/longesteffectiverangenotrequired
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# longestEffectiveRangeNotRequired

*Type Property*

If `NSAttributedStringEnumerationLongestEffectiveRangeNotRequired` option is supplied, then the longest effective range computation is not performed; the blocks may be invoked with consecutive attribute runs that have the same value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var longestEffectiveRangeNotRequired: NSAttributedString.EnumerationOptions { get }
```

## See Also

### Getting the enumeration options

- [`reverse`](reverse.md) — Causes the enumeration to occur in reverse.
