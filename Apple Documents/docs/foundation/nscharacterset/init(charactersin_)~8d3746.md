---
title: "init(charactersIn:)"
path: /documentation/foundation/nscharacterset/init(charactersin:)
url: https://developer.apple.com/documentation/foundation/nscharacterset/init(charactersin:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(charactersIn:)

*Initializer*

Returns a character set containing the characters in a given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(charactersIn aString: String)
```

## Parameters

- `aString`: A string containing characters for the new character set.

## Return Value

A character set containing the characters in `aString`. Returns an empty character set if `aString` is empty.

## See Also

### Creating a Custom Character Set

- [`init(coder:)`](init(coder_)~4dd5ba.md)
- [`init(range:)`](init(range_)~7e843b.md) — Returns a character set containing characters with Unicode values in a given range.
- [NSOpenStepUnicodeReservedBase](../1560803-nsopenstepunicodereservedbase.md) — Specifies lower bound for a Unicode character range reserved for Apple’s corporate use.
