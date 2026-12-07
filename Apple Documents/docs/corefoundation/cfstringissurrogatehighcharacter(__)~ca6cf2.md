---
title: "CFStringIsSurrogateHighCharacter(_:)"
path: /documentation/corefoundation/cfstringissurrogatehighcharacter(_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringissurrogatehighcharacter(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringIsSurrogateHighCharacter(_:)

*Function*

Returns a Boolean value that indicates whether a given character is a high character in a surrogate pair.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringIsSurrogateHighCharacter(_ character: UniChar) -> Bool
```

## Parameters

- `character`: A UTF-16 character.

## Return Value

`true` if `character` is a high character in a surrogate pair, otherwise `false`.

## See Also

### Managing Surrogates

- [`CFStringGetLongCharacterForSurrogatePair(_:_:)`](cfstringgetlongcharacterforsurrogatepair(____)~e98503.md) — Returns a UTF-32 character that corresponds to a given pair of UTF-16 surrogate characters.
- [`CFStringGetSurrogatePairForLongCharacter(_:_:)`](cfstringgetsurrogatepairforlongcharacter(____)~573db7.md) — Maps a given UTF-32 character to a pair of UTF-16 surrogate characters.
- [`CFStringIsSurrogateLowCharacter(_:)`](cfstringissurrogatelowcharacter(__)~0ee145.md) — Returns a Boolean value that indicates whether a given character is a low character in a surrogate pair.
