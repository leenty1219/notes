---
title: "CFStringCompareWithOptions(_:_:_:_:)"
path: /documentation/corefoundation/cfstringcomparewithoptions(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringcomparewithoptions(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringCompareWithOptions(_:_:_:_:)

*Function*

Compares a range of the characters in one string with that of another string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringCompareWithOptions(_ theString1: CFString!, _ theString2: CFString!, _ rangeToCompare: CFRange, _ compareOptions: CFStringCompareFlags) -> CFComparisonResult
```

## Parameters

- `theString1`: The first string to use in the comparison.
- `theString2`: The second string to use in the comparison.
- `rangeToCompare`: The range of characters in `theString1` to be used in the comparison to `theString2`. To use the whole string, pass the range `CFRangeMake(0, CFStringGetLength(theString1))` or use [`CFStringCompare(_:_:_:)`](cfstringcompare(______)~30fbb8.md). The specified range must not exceed the length of the string.
- `compareOptions`: Flags that select different types of comparisons, such as localized comparison, case-insensitive comparison, and non-literal comparison. If you want the default comparison behavior, pass `0`. See [String Comparison Flags](string-comparison-flags.md) for the available flags.

## Return Value

A [`CFComparisonResult`](cfcomparisonresult.md) value that indicates whether `theString1` is equal to, less than, or greater than `theString2`.

## Discussion

You can affect how the comparison proceeds by specifying one or more option flags in `compareOptions`.

If you want to compare one entire string with another string, use the [`CFStringCompare(_:_:_:)`](cfstringcompare(______)~30fbb8.md) function.

## See Also

### Comparing Strings

- [`CFStringCompare(_:_:_:)`](cfstringcompare(______)~30fbb8.md) — Compares one string with another string.
- [`CFStringCompareWithOptionsAndLocale(_:_:_:_:_:)`](cfstringcomparewithoptionsandlocale(__________)~3cc7b1.md) — Compares a range of the characters in one string with another string using a given locale.
- [`CFStringHasPrefix(_:_:)`](cfstringhasprefix(____)~b52dd0.md) — Determines if the character data of a string begin with a specified sequence of characters.
- [`CFStringHasSuffix(_:_:)`](cfstringhassuffix(____)~df5909.md) — Determines if a string ends with a specified sequence of characters.
