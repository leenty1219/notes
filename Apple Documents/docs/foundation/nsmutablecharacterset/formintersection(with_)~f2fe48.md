---
title: "formIntersection(with:)"
path: /documentation/foundation/nsmutablecharacterset/formintersection(with:)
url: https://developer.apple.com/documentation/foundation/nsmutablecharacterset/formintersection(with:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# formIntersection(with:)

*Instance Method*

Modifies the receiver so it contains only characters that exist in both the receiver and another set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func formIntersection(with otherSet: CharacterSet)
```

## Parameters

- `otherSet`: The character set with which to perform the intersection.

## See Also

### Combining Character Sets

- [`formUnion(with:)`](formunion(with_)~c7155b.md) — Modifies the receiver so it contains all characters that exist in either the receiver or another set.
