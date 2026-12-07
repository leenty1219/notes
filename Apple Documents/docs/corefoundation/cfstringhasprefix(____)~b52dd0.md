---
title: "CFStringHasPrefix(_:_:)"
path: /documentation/corefoundation/cfstringhasprefix(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringhasprefix(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringHasPrefix(_:_:)

*Function*

Determines if the character data of a string begin with a specified sequence of characters.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringHasPrefix(_ theString: CFString!, _ prefix: CFString!) -> Bool
```

## Parameters

- `theString`: The string to search.
- `prefix`: The prefix to search for.

## Return Value

`true` if `theString` begins with `prefix`, `false` if otherwise.

## See Also

### Comparing Strings

- [`CFStringCompare(_:_:_:)`](cfstringcompare(______)~30fbb8.md) — Compares one string with another string.
- [`CFStringCompareWithOptions(_:_:_:_:)`](cfstringcomparewithoptions(________)~bbeee6.md) — Compares a range of the characters in one string with that of another string.
- [`CFStringCompareWithOptionsAndLocale(_:_:_:_:_:)`](cfstringcomparewithoptionsandlocale(__________)~3cc7b1.md) — Compares a range of the characters in one string with another string using a given locale.
- [`CFStringHasSuffix(_:_:)`](cfstringhassuffix(____)~df5909.md) — Determines if a string ends with a specified sequence of characters.
