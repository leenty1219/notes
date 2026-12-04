---
title: "insert(_:at:)"
path: /documentation/foundation/nsmutablestring/insert(_:at:)
url: https://developer.apple.com/documentation/foundation/nsmutablestring/insert(_:at:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# insert(_:at:)

*Instance Method*

Inserts into the receiver the characters of a given string at a given location.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func insert(_ aString: String, at loc: Int)
```

## Parameters

- `aString`: The string to insert into the receiver. `aString` must not be `nil`.
- `loc`: The location at which `aString` is inserted. The location must not exceed the bounds of the receiver.

  > **Important**
>
>  Raises an `NSRangeException` if `loc` lies beyond the end of the string.

## Discussion

The new characters begin at `loc` and the existing characters from `loc` to the end are shifted by the length of `aString`.

This method treats the length of the string as a valid index value that returns an empty string.

## See Also

### Modifying a String

- [`append(_:)`](append(__)~1fd0af.md) — Adds to the end of the receiver the characters of a given string.
- [`applyTransform(_:reverse:range:updatedRange:)`](applytransform(__reverse_range_updatedrange_)~6937df.md) — Transliterates the receiver by applying a specified ICU string transform.
- [`deleteCharacters(in:)`](deletecharacters(in_)~d79d0a.md) — Removes from the receiver the characters in a given range.
- [`replaceCharacters(in:with:)`](replacecharacters(in_with_)~c3d4ec.md) — Replaces the characters from `range` with those in `aString`.
- [`replaceOccurrences(of:with:options:range:)`](replaceoccurrences(of_with_options_range_)~36cecb.md) — Replaces all occurrences of a given string in a given range with another given string, returning the number of replacements.
- [`setString(_:)`](setstring(__)~2de5d8.md) — Replaces the characters of the receiver with those in a given string.
