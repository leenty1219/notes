---
title: "index(_:offsetByUnicodeScalars:)"
path: /documentation/foundation/attributedstringprotocol/index(_:offsetbyunicodescalars:)
url: https://developer.apple.com/documentation/foundation/attributedstringprotocol/index(_:offsetbyunicodescalars:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# index(_:offsetByUnicodeScalars:)

*Instance Method*

Returns the position of the Unicode scalar offset a given distance, measured in Unicode scalars, from a given string index.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func index(_ i: AttributedString.Index, offsetByUnicodeScalars distance: Int) -> AttributedString.Index
```

## Parameters

- `i`: The index of a position in the string.
- `distance`: The number of Unicode scalars to advance by.

## Return Value

The position of the Unicode scalar offset `distance` Unicode scalars from position `i`.

## See Also

### Accessing Indices

- [`startIndex`](startindex.md) — The position of the first character in a nonempty attributed string.
- [`endIndex`](endindex.md) — A string’s past-the-end position — the position one greater than the last valid subscript argument.
- [`index(_:offsetByCharacters:)`](index(__offsetbycharacters_)~c4deee.md) — Returns the position of the character offset a given distance, measured in characters, from a given string index.
- [`index(_:offsetByRuns:)`](index(__offsetbyruns_)~6f7d5c.md) — Returns the position of the run offset a given number of runs from a given string index.
- [`index(afterCharacter:)`](index(aftercharacter_)~b2f80e.md) — Returns the position of the character immediately after another charcter indicated by an index.
- [`index(afterRun:)`](index(afterrun_)~cf183b.md) — Returns the position of the run immediately after a run indicated by an index.
- [`index(afterUnicodeScalar:)`](index(afterunicodescalar_)~6de1ad.md) — Returns the position of the Unicode scalar immediately after a Unicode scalar indicated by an index.
- [`index(beforeCharacter:)`](index(beforecharacter_)~7ff2ea.md) — Returns the position of the character immediately before another charcter indicated by an index.
- [`index(beforeRun:)`](index(beforerun_)~fcfe70.md) — Returns the position of the run immediately before a run indicated by an index.
- [`index(beforeUnicodeScalar:)`](index(beforeunicodescalar_)~29660d.md) — Returns the position of the Unicode scalar immediately before a Unicode scalar indicated by an index.
- [`AttributedString.Index`](../attributedstring/index.md) — A type that represents the position of a character or code unit within an attributed string.
