---
title: "setString(_:)"
path: /documentation/foundation/nsmutablestring/setstring(_:)
url: https://developer.apple.com/documentation/foundation/nsmutablestring/setstring(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setString(_:)

*Instance Method*

Replaces the characters of the receiver with those in a given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setString(_ aString: String)
```

## Parameters

- `aString`: The string with which to replace the receiver’s content. `aString` must not be `nil`.

## See Also

### Modifying a String

- [`append(_:)`](append(__)~1fd0af.md) — Adds to the end of the receiver the characters of a given string.
- [`applyTransform(_:reverse:range:updatedRange:)`](applytransform(__reverse_range_updatedrange_)~6937df.md) — Transliterates the receiver by applying a specified ICU string transform.
- [`deleteCharacters(in:)`](deletecharacters(in_)~d79d0a.md) — Removes from the receiver the characters in a given range.
- [`insert(_:at:)`](insert(__at_)~2422c5.md) — Inserts into the receiver the characters of a given string at a given location.
- [`replaceCharacters(in:with:)`](replacecharacters(in_with_)~c3d4ec.md) — Replaces the characters from `range` with those in `aString`.
- [`replaceOccurrences(of:with:options:range:)`](replaceoccurrences(of_with_options_range_)~36cecb.md) — Replaces all occurrences of a given string in a given range with another given string, returning the number of replacements.
