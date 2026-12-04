---
title: "scanLocation"
path: /documentation/foundation/scanner/scanlocation
url: https://developer.apple.com/documentation/foundation/scanner/scanlocation
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# scanLocation

*Instance Property*

The character position at which the receiver will begin its next scanning operation.

**Availability:** iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
var scanLocation: Int { get set }
```

## Discussion

Raises an `NSRangeException` if `index` is beyond the end of the string being scanned.

This property is useful for backing up to rescan after an error.

Rather than setting the scan location directly to skip known sequences of characters, use [`scanString(_:into:)`](scanstring(__into_)~860996.md) or [`scanCharacters(from:into:)`](scancharacters(from_into_)~ef51a7.md), which allow you to verify that the expected substring (or set of characters) is in fact present.

## See Also

### Configuring a Scanner

- [`caseSensitive`](casesensitive.md) — Flag that indicates whether the receiver distinguishes case in the characters it scans.
- [`charactersToBeSkipped`](characterstobeskipped.md) — Character set containing the characters the scanner ignores when looking for a scannable element.
- [`locale`](locale.md) — The locale to use when scanning.
