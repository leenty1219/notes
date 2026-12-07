---
title: "scanCharacters(from:into:)"
path: /documentation/foundation/scanner/scancharacters(from:into:)
url: https://developer.apple.com/documentation/foundation/scanner/scancharacters(from:into:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# scanCharacters(from:into:)

*Instance Method*

Scans the string as long as characters from a given character set are encountered, accumulating characters into a string that’s returned by reference.

**Availability:** iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
func scanCharacters(from set: CharacterSet, into result: AutoreleasingUnsafeMutablePointer<NSString?>?) -> Bool
```

## Parameters

- `set`: The set of characters to scan.
- `result`: Upon return, contains the characters scanned.

## Return Value

[`true`](../../swift/true.md) if the receiver scanned any characters, otherwise [`false`](../../swift/false.md).

## Discussion

Invoke this method with `NULL` as `stringValue` to simply scan past a given set of characters.

## See Also

### Scanning Characters and Strings

- [`scanUpToCharacters(from:into:)`](scanuptocharacters(from_into_)~d66592.md) — Scans the string until a character from a given character set is encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
- [`scanString(_:into:)`](scanstring(__into_)~860996.md) — Scans a given string, returning an equivalent string object by reference if a match is found. *(deprecated)*
- [`scanUpTo(_:into:)`](scanupto(__into_)~64e510.md) — Scans the string until a given string is encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
