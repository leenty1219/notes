---
title: "CFCharacterSetAddCharactersInString(_:_:)"
path: /documentation/corefoundation/cfcharactersetaddcharactersinstring(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetaddcharactersinstring(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetAddCharactersInString(_:_:)

*Function*

Adds the characters in a given string to a character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetAddCharactersInString(_ theSet: CFMutableCharacterSet!, _ theString: CFString!)
```

## Parameters

- `theSet`: The character set to modify.
- `theString`: A string containing the characters to add to `theSet`.

## See Also

### Adding Characters

- [`CFCharacterSetAddCharactersInRange(_:_:)`](cfcharactersetaddcharactersinrange(____)~bd5c66.md) — Adds a given range to a character set.
