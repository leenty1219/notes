---
title: "CFStringGetSurrogatePairForLongCharacter(_:_:)"
path: /documentation/corefoundation/cfstringgetsurrogatepairforlongcharacter(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringgetsurrogatepairforlongcharacter(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringGetSurrogatePairForLongCharacter(_:_:)

*Function*

Maps a given UTF-32 character to a pair of UTF-16 surrogate characters.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFStringGetSurrogatePairForLongCharacter(_ character: UTF32Char, _ surrogates: UnsafeMutablePointer<UniChar>!) -> Bool
```

## Parameters

- `character`: A UTF-32 character.
- `surrogates`: A buffer to contain the returned surrogate pair.

  The buffer must have space for at least 2 UTF-16 characters.

## Return Value

`true` if `character` is mapped to a surrogate pair, otherwise `false`.

## See Also

### Managing Surrogates

- [`CFStringGetLongCharacterForSurrogatePair(_:_:)`](cfstringgetlongcharacterforsurrogatepair(____)~e98503.md) — Returns a UTF-32 character that corresponds to a given pair of UTF-16 surrogate characters.
- [`CFStringIsSurrogateHighCharacter(_:)`](cfstringissurrogatehighcharacter(__)~ca6cf2.md) — Returns a Boolean value that indicates whether a given character is a high character in a surrogate pair.
- [`CFStringIsSurrogateLowCharacter(_:)`](cfstringissurrogatelowcharacter(__)~0ee145.md) — Returns a Boolean value that indicates whether a given character is a low character in a surrogate pair.
