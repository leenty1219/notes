---
title: "reverse"
path: /documentation/foundation/nsenumerationoptions/reverse
url: https://developer.apple.com/documentation/foundation/nsenumerationoptions/reverse
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# reverse

*Type Property*

Specifies that the enumeration should be performed in reverse.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var reverse: NSEnumerationOptions { get }
```

## Discussion

This option is available for `NSArray` and `NSIndexSet` classes; its behavior is undefined for `NSDictionary` and `NSSet` classes, or when combined with the `NSEnumerationConcurrent` flag.

## See Also

### Constants

- [`concurrent`](concurrent.md) — Specifies that the Block enumeration should be concurrent.
