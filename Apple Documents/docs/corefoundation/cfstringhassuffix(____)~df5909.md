---
title: "CFStringHasSuffix(_:_:)"
path: /documentation/corefoundation/cfstringhassuffix(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringhassuffix(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringHasSuffix(_:_:)

*Function*

Determines if a string ends with a specified sequence of characters.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringHasSuffix(_ theString: CFString!, _ suffix: CFString!) -> Bool
```

## Parameters

- `theString`: The string to be evaluated.
- `suffix`: The suffix to search for.

## Return Value

`true` if `theString` ends with `suffix`, `false` otherwise.

## See Also

### Comparing Strings

- [`CFStringCompare(_:_:_:)`](cfstringcompare(______)~30fbb8.md) — Compares one string with another string.
- [`CFStringCompareWithOptions(_:_:_:_:)`](cfstringcomparewithoptions(________)~bbeee6.md) — Compares a range of the characters in one string with that of another string.
- [`CFStringCompareWithOptionsAndLocale(_:_:_:_:_:)`](cfstringcomparewithoptionsandlocale(__________)~3cc7b1.md) — Compares a range of the characters in one string with another string using a given locale.
- [`CFStringHasPrefix(_:_:)`](cfstringhasprefix(____)~b52dd0.md) — Determines if the character data of a string begin with a specified sequence of characters.
