---
title: "caseSensitive"
path: /documentation/foundation/scanner/casesensitive
url: https://developer.apple.com/documentation/foundation/scanner/casesensitive
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# caseSensitive

*Instance Property*

Flag that indicates whether the receiver distinguishes case in the characters it scans.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var caseSensitive: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the receiver distinguishes case in the characters it scans, otherwise [`false`](../../swift/false.md). The default value is [`false`](../../swift/false.md). Note that case sensitivity doesn’t apply to the characters to be skipped.

## See Also

### Configuring a Scanner

- [`scanLocation`](scanlocation.md) — The character position at which the receiver will begin its next scanning operation. *(deprecated)*
- [`charactersToBeSkipped`](characterstobeskipped.md) — Character set containing the characters the scanner ignores when looking for a scannable element.
- [`locale`](locale.md) — The locale to use when scanning.
