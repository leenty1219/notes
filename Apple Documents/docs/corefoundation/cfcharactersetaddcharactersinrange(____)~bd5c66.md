---
title: "CFCharacterSetAddCharactersInRange(_:_:)"
path: /documentation/corefoundation/cfcharactersetaddcharactersinrange(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetaddcharactersinrange(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetAddCharactersInRange(_:_:)

*Function*

Adds a given range to a character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetAddCharactersInRange(_ theSet: CFMutableCharacterSet!, _ theRange: CFRange)
```

## Parameters

- `theSet`: The character set to modify.
- `theRange`: The range to add to the character set. The range is specified in 32-bits in UTF-32 format, and must lie within the valid Unicode character range (from `0x00000` to `0x10FFFF`).

## See Also

### Adding Characters

- [`CFCharacterSetAddCharactersInString(_:_:)`](cfcharactersetaddcharactersinstring(____)~1fdd20.md) — Adds the characters in a given string to a character set.
