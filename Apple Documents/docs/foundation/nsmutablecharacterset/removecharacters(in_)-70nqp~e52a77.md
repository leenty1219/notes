---
title: "removeCharacters(in:)"
path: /documentation/foundation/nsmutablecharacterset/removecharacters(in:)-70nqp
url: https://developer.apple.com/documentation/foundation/nsmutablecharacterset/removecharacters(in:)-70nqp
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeCharacters(in:)

*Instance Method*

Removes from the receiver the characters whose Unicode values are in a given range.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeCharacters(in aRange: NSRange)
```

## Parameters

- `aRange`: The range of characters to remove. `aRange.location` is the value of the first character to remove; `aRange.location + aRange.length – 1` is the value of the last. If `aRange.length` is `0`, this method has no effect.

## See Also

### Adding and Removing Characters

- [`addCharacters(in:)`](addcharacters(in_)-4ppyw~98d706.md) — Adds to the receiver the characters whose Unicode values are in a given range.
- [`addCharacters(in:)`](addcharacters(in_)-7q02~59a706.md) — Adds to the receiver the characters in a given string.
- [`removeCharacters(in:)`](removecharacters(in_)-762gt~b28494.md) — Removes from the receiver the characters in a given string.
