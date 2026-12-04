---
title: "scanString(_:into:)"
path: /documentation/foundation/scanner/scanstring(_:into:)
url: https://developer.apple.com/documentation/foundation/scanner/scanstring(_:into:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)"
---

# scanString(_:into:)

*Instance Method*

Scans a given string, returning an equivalent string object by reference if a match is found.

**Availability:** iOS 2.0+ (deprecated 13.0), iPadOS 2.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 6.0)

```swift
func scanString(_ string: String, into result: AutoreleasingUnsafeMutablePointer<NSString?>?) -> Bool
```

## Parameters

- `string`: The string for which to scan at the current scan location.
- `result`: Upon return, if the receiver contains a string equivalent to `string` at the current scan location, contains a string equivalent to `string`.

## Return Value

[`true`](../../swift/true.md) if `string` matches the characters at the scan location, otherwise [`false`](../../swift/false.md).

## Discussion

If `string` is present at the current scan location, then the current scan location is advanced to after the string; otherwise the scan location does not change.

Invoke this method with `NULL` as `stringValue` to simply scan past a given string.

## See Also

### Scanning Characters and Strings

- [`scanCharacters(from:into:)`](scancharacters(from_into_)~ef51a7.md) — Scans the string as long as characters from a given character set are encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
- [`scanUpToCharacters(from:into:)`](scanuptocharacters(from_into_)~d66592.md) — Scans the string until a character from a given character set is encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
- [`scanUpTo(_:into:)`](scanupto(__into_)~64e510.md) — Scans the string until a given string is encountered, accumulating characters into a string that’s returned by reference. *(deprecated)*
