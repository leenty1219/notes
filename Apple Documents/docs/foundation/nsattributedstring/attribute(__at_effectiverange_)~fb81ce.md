---
title: "attribute(_:at:effectiveRange:)"
path: /documentation/foundation/nsattributedstring/attribute(_:at:effectiverange:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/attribute(_:at:effectiverange:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attribute(_:at:effectiveRange:)

*Instance Method*

Returns the value for an attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func attribute(_ attrName: NSAttributedString.Key, at location: Int, effectiveRange range: NSRangePointer?) -> Any?
```

## Parameters

- `attrName`: The name of an attribute.
- `location`: The index for which to return attributes. This value must not exceed the bounds of the receiver.

  > **Important**
>
>  Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if `index` lies beyond the end of the receiver’s characters.
- `range`: If non-`NULL`:

  - If the named attribute exists at `index`, upon return `aRange` contains a range over which the named attribute’s value applies.
- If the named attribute does not exist at `index`, upon return `aRange` contains the range over which the attribute does not exist.

  The range isn’t necessarily the maximum range covered by `attributeName`, and its extent is implementation-dependent. If you need the maximum range, use [`attribute(_:at:longestEffectiveRange:in:)`](attribute(__at_longesteffectiverange_in_)~d9abde.md). If you don’t need this value, pass `NULL`.

## Return Value

The value for the attribute named `attrName` of the character at `location`, or `nil` if there is no such attribute.

## Discussion

For a list of possible attributes, see [`NSAttributedString.Key`](key.md).

## See Also

### Getting attributes for a range of text

- [`attributes(at:effectiveRange:)`](attributes(at_effectiverange_)~08abd0.md) — Returns the attributes for the character at the specified index.
- [`attributes(at:longestEffectiveRange:in:)`](attributes(at_longesteffectiverange_in_)~1fe231.md) — Returns the attributes for the character at the specified index and, by reference, the range where the attributes apply.
- [`attribute(_:at:longestEffectiveRange:in:)`](attribute(__at_longesteffectiverange_in_)~d9abde.md) — Returns the value for the attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.
- [`enumerateAttribute(_:in:options:using:)`](enumerateattribute(__in_options_using_)~e7c481.md) — Executes the specified closure or block for each range of a particular attribute in the attributed string.
- [`enumerateAttributes(in:options:using:)`](enumerateattributes(in_options_using_)~3fd211.md) — Executes the specified closure or block for each range of attributes in the attributed string.
- [`NSAttributedString.EnumerationOptions`](enumerationoptions.md) — Options for enumerating attributes.
