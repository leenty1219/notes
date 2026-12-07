---
title: "attribute(_:at:longestEffectiveRange:in:)"
path: /documentation/foundation/nsattributedstring/attribute(_:at:longesteffectiverange:in:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/attribute(_:at:longesteffectiverange:in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attribute(_:at:longestEffectiveRange:in:)

*Instance Method*

Returns the value for the attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func attribute(_ attrName: NSAttributedString.Key, at location: Int, longestEffectiveRange range: NSRangePointer?, in rangeLimit: NSRange) -> Any?
```

## Parameters

- `attrName`: The name of an attribute.
- `location`: The index at which to test for `attributeName`.
- `range`: If non-`NULL`:

  - If the named attribute exists at `index`, upon return `aRange` contains the full range over which the value of the named attribute is the same as that at `index`, clipped to `rangeLimit`.
- If the named attribute does not exist at `index`, upon return `aRange` contains the full range over which the attribute does not exist, clipped to `rangeLimit`.

  If you don’t need this value, pass `NULL`.
- `rangeLimit`: The range over which to search for continuous presence of `attributeName`. This value must not exceed the bounds of the receiver.

## Return Value

The value for the attribute named `attributeName` of the character at `index`, or `nil` if there is no such attribute.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if `index` or any part of `rangeLimit` lies beyond the end of the receiver’s characters.

If you don’t need the longest effective range, it’s far more efficient to use the [`attribute(_:at:effectiveRange:)`](attribute(__at_effectiverange_)~fb81ce.md) method to retrieve the attribute value.

For a list of possible attributes, see [`NSAttributedString.Key`](key.md).

## See Also

### Getting attributes for a range of text

- [`attributes(at:effectiveRange:)`](attributes(at_effectiverange_)~08abd0.md) — Returns the attributes for the character at the specified index.
- [`attributes(at:longestEffectiveRange:in:)`](attributes(at_longesteffectiverange_in_)~1fe231.md) — Returns the attributes for the character at the specified index and, by reference, the range where the attributes apply.
- [`attribute(_:at:effectiveRange:)`](attribute(__at_effectiverange_)~fb81ce.md) — Returns the value for an attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.
- [`enumerateAttribute(_:in:options:using:)`](enumerateattribute(__in_options_using_)~e7c481.md) — Executes the specified closure or block for each range of a particular attribute in the attributed string.
- [`enumerateAttributes(in:options:using:)`](enumerateattributes(in_options_using_)~3fd211.md) — Executes the specified closure or block for each range of attributes in the attributed string.
- [`NSAttributedString.EnumerationOptions`](enumerationoptions.md) — Options for enumerating attributes.
