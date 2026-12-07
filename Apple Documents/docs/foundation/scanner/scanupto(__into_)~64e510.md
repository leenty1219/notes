---
title: "scanUpTo(_:into:)"
path: /documentation/foundation/scanner/scanupto(_:into:)
url: https://developer.apple.com/documentation/foundation/scanner/scanupto(_:into:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# scanUpTo(_:into:)

*Instance Method*

Scans the string until a given string is encountered, accumulating characters into a string that’s returned by reference.

**Availability:** iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
func scanUpTo(_ string: String, into result: AutoreleasingUnsafeMutablePointer<NSString?>?) -> Bool
```

## Parameters

- `string`: The string to scan up to.
- `result`: Upon return, contains any characters that were scanned.

## Return Value

[`true`](../../swift/true.md) if the receiver scans any characters, otherwise [`false`](../../swift/false.md).

If the only scanned characters are in the [`charactersToBeSkipped`](characterstobeskipped.md) character set (which by default is the whitespace and newline character set), then this method returns [`false`](../../swift/false.md).

## Discussion

If `stopString` is present in the receiver, then on return the scan location is set to the beginning of that string.

If `stopString` is the first string in the receiver, then the method returns [`false`](../../swift/false.md) and `stringValue` is not changed.

If the search string (`stopString`) isn’t present in the scanner’s source string, the remainder of the source string is put into `stringValue`, the receiver’s `scanLocation` is advanced to the end of the source string, and the method returns [`true`](../../swift/true.md).

Invoke this method with `NULL` as `stringValue` to simply scan up to a given string.

## See Also

### Scanning Characters and Strings

- [`scanCharacters(from:into:)`](scancharacters(from_into_)~ef51a7.md) — Scans the string as long as characters from a given character set are encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
- [`scanUpToCharacters(from:into:)`](scanuptocharacters(from_into_)~d66592.md) — Scans the string until a character from a given character set is encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
- [`scanString(_:into:)`](scanstring(__into_)~860996.md) — Scans a given string, returning an equivalent string object by reference if a match is found. *(deprecated)*
