---
title: "Decimal.FormatStyle.Attributed"
path: /documentation/foundation/decimal/formatstyle/attributed-swift.struct
url: https://developer.apple.com/documentation/foundation/decimal/formatstyle/attributed-swift.struct
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Decimal.FormatStyle.Attributed

*Structure*

A format style that converts integers into attributed strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Attributed
```

## Overview

Use the [`attributed`](../../integerformatstyle/attributed-swift.property.md) modifier on a [`FloatingPointFormatStyle`](../../floatingpointformatstyle.md) to create a format style of this type.

The attributed strings that this format style creates contain attributes from the [`AttributeScopes.FoundationAttributes.NumberFormatAttributes`](../../attributescopes/foundationattributes/numberformatattributes.md) attribute scope. Use these attributes to determine which runs of the attributed string represent different parts of the formatted value.

The following example finds runs of the attributed string that represent different parts of a formatted currency, and adds additional attributes like [`foregroundColor`](../../attributescopes/swiftuiattributes/foregroundcolor.md) and [`inlinePresentationIntent`](../../attributescopes/foundationattributes/inlinepresentationintent.md).

```swift
func attributedPrice(price: Decimal) -> AttributedString {
    var attributedPrice = price.formatted(
        .currency(code: "USD")
        .attributed)

    for run in attributedPrice.runs {
        if run.attributes.numberSymbol == .currency ||
            run.attributes.numberSymbol == .decimalSeparator  {
            attributedPrice[run.range].foregroundColor = .red
        }
        if run.attributes.numberPart == .integer ||
            run.attributes.numberPart == .fraction {
            attributedPrice[run.range].inlinePresentationIntent = [.stronglyEmphasized]
        }
    }
    return attributedPrice
}
```

User interface frameworks like SwiftUI can use these attributes when presenting the attributed string, as seen here:

![The currency value $1,234.56, with the dollar sign and decimal separator in red, and the digits in bold.](https://developer.apple.com/images/com.apple.foundation/media-4099417@2x.png)

## Topics

### Formatting a decimal value

- [`format(_:)`](attributed-swift.struct/format(__)~201f7f.md) — Formats a decimal value, using this style.

### Modifying the locale

- [`locale(_:)`](attributed-swift.struct/locale(__)~845ef4.md) — Modifies the format style to use the specified locale.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`FormatStyle`](../../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating attributed strings

- [`attributed`](attributed-swift.property.md) — An attributed format style based on the decimal format style.
