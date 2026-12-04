---
title: "CFCharacterSetRemoveCharactersInRange(_:_:)"
path: /documentation/corefoundation/cfcharactersetremovecharactersinrange(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetremovecharactersinrange(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetRemoveCharactersInRange(_:_:)

*Function*

Removes a given range of Unicode characters from a character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetRemoveCharactersInRange(_ theSet: CFMutableCharacterSet!, _ theRange: CFRange)
```

## Parameters

- `theSet`: The character set to modify.
- `theRange`: The range to remove from the character set. The range is specified in 32-bits in UTF-32 format, and must lie within the valid Unicode character range (from `0x00000` to `0x10FFFF`).

## See Also

### Removing Characters

- [`CFCharacterSetRemoveCharactersInString(_:_:)`](cfcharactersetremovecharactersinstring(____)~e9413f.md) — Removes the characters in a given string from a character set.
