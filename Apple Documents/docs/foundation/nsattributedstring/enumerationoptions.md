---
title: "NSAttributedString.EnumerationOptions"
path: /documentation/foundation/nsattributedstring/enumerationoptions
url: https://developer.apple.com/documentation/foundation/nsattributedstring/enumerationoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSAttributedString.EnumerationOptions

*Structure*

Options for enumerating attributes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct EnumerationOptions
```

## Overview

These constants describe the options available to the [`enumerateAttribute(_:in:options:using:)`](enumerateattribute(__in_options_using_)~e7c481.md) and [`enumerateAttributes(in:options:using:)`](enumerateattributes(in_options_using_)~3fd211.md) methods.

## Topics

### Getting the enumeration options

- [`reverse`](enumerationoptions/reverse.md) — Causes the enumeration to occur in reverse.
- [`longestEffectiveRangeNotRequired`](enumerationoptions/longesteffectiverangenotrequired.md) — If `NSAttributedStringEnumerationLongestEffectiveRangeNotRequired` option is supplied, then the longest effective range computation is not performed; the blocks may be invoked with consecutive attribute runs that have the same value.

### Creating an enumeration option

- [`init(rawValue:)`](enumerationoptions/init(rawvalue_)~856649.md)
- [`reverse`](enumerationoptions/reverse.md) — Causes the enumeration to occur in reverse.
- [`longestEffectiveRangeNotRequired`](enumerationoptions/longesteffectiverangenotrequired.md) — If `NSAttributedStringEnumerationLongestEffectiveRangeNotRequired` option is supplied, then the longest effective range computation is not performed; the blocks may be invoked with consecutive attribute runs that have the same value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Getting attributes for a range of text

- [`attributes(at:effectiveRange:)`](attributes(at_effectiverange_)~08abd0.md) — Returns the attributes for the character at the specified index.
- [`attributes(at:longestEffectiveRange:in:)`](attributes(at_longesteffectiverange_in_)~1fe231.md) — Returns the attributes for the character at the specified index and, by reference, the range where the attributes apply.
- [`attribute(_:at:effectiveRange:)`](attribute(__at_effectiverange_)~fb81ce.md) — Returns the value for an attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.
- [`attribute(_:at:longestEffectiveRange:in:)`](attribute(__at_longesteffectiverange_in_)~d9abde.md) — Returns the value for the attribute with the specified name of the character at the specified index and, by reference, the range where the attribute applies.
- [`enumerateAttribute(_:in:options:using:)`](enumerateattribute(__in_options_using_)~e7c481.md) — Executes the specified closure or block for each range of a particular attribute in the attributed string.
- [`enumerateAttributes(in:options:using:)`](enumerateattributes(in_options_using_)~3fd211.md) — Executes the specified closure or block for each range of attributes in the attributed string.
