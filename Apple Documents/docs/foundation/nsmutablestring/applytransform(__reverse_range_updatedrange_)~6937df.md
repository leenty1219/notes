---
title: "applyTransform(_:reverse:range:updatedRange:)"
path: /documentation/foundation/nsmutablestring/applytransform(_:reverse:range:updatedrange:)
url: https://developer.apple.com/documentation/foundation/nsmutablestring/applytransform(_:reverse:range:updatedrange:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# applyTransform(_:reverse:range:updatedRange:)

*Instance Method*

Transliterates the receiver by applying a specified ICU string transform.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func applyTransform(_ transform: StringTransform, reverse: Bool, range: NSRange, updatedRange resultingRange: NSRangePointer?) -> Bool
```

## Parameters

- `transform`: The transformation to apply. For a list of possible values, see [String Transformations](../string-transformations.md). If the specified transform does not exist, the receiver is not modified, and this method returns [`false`](../../swift/false.md).
- `reverse`: Whether an inverse transform should be used. If the specified transform does not have an inverse, the receiver is not modified, and this method returns [`false`](../../swift/false.md).
- `range`: The range of the string to transform. `range` must not exceed the bounds of the receiver.

  > **Important**
>
>  Raises an `NSRangeException` if any part of `aRange` lies beyond the end of the string.
- `resultingRange`: If the transform was successfully applied, upon return contains the range of the transformed string.

## Return Value

[`true`](../../swift/true.md) if the transform was successfully applied. Otherwise, [`false`](../../swift/false.md).

## Discussion

In addition to the provided transformation constants, you may use any valid ICU transform ID as defined in the [ICU User Guide](http://userguide.icu-project.org/transforms/general). However, arbitrary ICU transform rules are not supported.

## See Also

### Modifying a String

- [`append(_:)`](append(__)~1fd0af.md) — Adds to the end of the receiver the characters of a given string.
- [`deleteCharacters(in:)`](deletecharacters(in_)~d79d0a.md) — Removes from the receiver the characters in a given range.
- [`insert(_:at:)`](insert(__at_)~2422c5.md) — Inserts into the receiver the characters of a given string at a given location.
- [`replaceCharacters(in:with:)`](replacecharacters(in_with_)~c3d4ec.md) — Replaces the characters from `range` with those in `aString`.
- [`replaceOccurrences(of:with:options:range:)`](replaceoccurrences(of_with_options_range_)~36cecb.md) — Replaces all occurrences of a given string in a given range with another given string, returning the number of replacements.
- [`setString(_:)`](setstring(__)~2de5d8.md) — Replaces the characters of the receiver with those in a given string.
