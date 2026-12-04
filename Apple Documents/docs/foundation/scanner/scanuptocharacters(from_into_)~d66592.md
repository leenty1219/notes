---
title: "scanUpToCharacters(from:into:)"
path: /documentation/foundation/scanner/scanuptocharacters(from:into:)
url: https://developer.apple.com/documentation/foundation/scanner/scanuptocharacters(from:into:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# scanUpToCharacters(from:into:)

*Instance Method*

Scans the string until a character from a given character set is encountered, accumulating characters into a string that’s returned by reference.

**Availability:** iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
func scanUpToCharacters(from set: CharacterSet, into result: AutoreleasingUnsafeMutablePointer<NSString?>?) -> Bool
```

## Parameters

- `set`: The set of characters up to which to scan.
- `result`: Upon return, contains the characters scanned.

## Return Value

[`true`](../../swift/true.md) if the receiver scanned any characters, otherwise [`false`](../../swift/false.md).

If the only scanned characters are in the [`charactersToBeSkipped`](characterstobeskipped.md) character set (which is the whitespace and newline character set by default), then returns [`false`](../../swift/false.md).

## Discussion

Invoke this method with `NULL` as `stringValue` to simply scan up to a given set of characters.

If no characters in `stopSet` are present in the scanner’s source string, the remainder of the source string is put into `stringValue`, the receiver’s `scanLocation` is advanced to the end of the source string, and the method returns [`true`](../../swift/true.md).

## See Also

### Scanning Characters and Strings

- [`scanCharacters(from:into:)`](scancharacters(from_into_)~ef51a7.md) — Scans the string as long as characters from a given character set are encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
- [`scanString(_:into:)`](scanstring(__into_)~860996.md) — Scans a given string, returning an equivalent string object by reference if a match is found. *(deprecated)*
- [`scanUpTo(_:into:)`](scanupto(__into_)~64e510.md) — Scans the string until a given string is encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
