---
title: "CFCharacterSetRemoveCharactersInString(_:_:)"
path: /documentation/corefoundation/cfcharactersetremovecharactersinstring(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetremovecharactersinstring(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetRemoveCharactersInString(_:_:)

*Function*

Removes the characters in a given string from a character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetRemoveCharactersInString(_ theSet: CFMutableCharacterSet!, _ theString: CFString!)
```

## Parameters

- `theSet`: The character set to modify.
- `theString`: A string containing the characters to remove from `theSet`.

## See Also

### Removing Characters

- [`CFCharacterSetRemoveCharactersInRange(_:_:)`](cfcharactersetremovecharactersinrange(____)~2f8d83.md) — Removes a given range of Unicode characters from a character set.
