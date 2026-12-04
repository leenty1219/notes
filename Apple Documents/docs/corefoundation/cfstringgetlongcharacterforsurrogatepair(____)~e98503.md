---
title: "CFStringGetLongCharacterForSurrogatePair(_:_:)"
path: /documentation/corefoundation/cfstringgetlongcharacterforsurrogatepair(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringgetlongcharacterforsurrogatepair(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetLongCharacterForSurrogatePair(_:_:)

*Function*

Returns a UTF-32 character that corresponds to a given pair of UTF-16 surrogate characters.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetLongCharacterForSurrogatePair(_ surrogateHigh: UniChar, _ surrogateLow: UniChar) -> UTF32Char
```

## Parameters

- `surrogateHigh`: The high surrogate character.
- `surrogateLow`: The low surrogate character.

## Return Value

A UTF32Char that corresponds to the combination of `surrogateHigh` and `surrogateLow`.

## See Also

### Managing Surrogates

- [`CFStringGetSurrogatePairForLongCharacter(_:_:)`](cfstringgetsurrogatepairforlongcharacter(____)~573db7.md) — Maps a given UTF-32 character to a pair of UTF-16 surrogate characters.
- [`CFStringIsSurrogateHighCharacter(_:)`](cfstringissurrogatehighcharacter(__)~ca6cf2.md) — Returns a Boolean value that indicates whether a given character is a high character in a surrogate pair.
- [`CFStringIsSurrogateLowCharacter(_:)`](cfstringissurrogatelowcharacter(__)~0ee145.md) — Returns a Boolean value that indicates whether a given character is a low character in a surrogate pair.
