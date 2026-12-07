---
title: "isAtEnd"
path: /documentation/foundation/scanner/isatend
url: https://developer.apple.com/documentation/foundation/scanner/isatend
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isAtEnd

*Instance Property*

Flag that indicates whether the receiver has exhausted all significant characters.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isAtEnd: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver has exhausted all significant characters in its string, otherwise [`false`](../../swift/false.md).

If only characters from the set to be skipped remain, returns [`true`](../../swift/true.md).

## See Also

### Related Documentation

- [`charactersToBeSkipped`](characterstobeskipped.md) — Character set containing the characters the scanner ignores when looking for a scannable element.
