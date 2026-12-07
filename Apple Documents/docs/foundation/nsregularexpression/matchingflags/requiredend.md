---
title: "requiredEnd"
path: /documentation/foundation/nsregularexpression/matchingflags/requiredend
url: https://developer.apple.com/documentation/foundation/nsregularexpression/matchingflags/requiredend
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# requiredEnd

*Type Property*

Set when the current match depended on the location of the end of the search range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var requiredEnd: NSRegularExpression.MatchingFlags { get }
```

## See Also

### Constants

- [`progress`](progress.md) — Set when the Block is called to report progress during a long-running match operation.
- [`completed`](completed.md) — Set when the Block is called after matching has completed.
- [`hitEnd`](hitend.md) — Set when the current match operation reached the end of the search range.
- [`internalError`](internalerror.md) — Set when matching failed due to an internal error.
