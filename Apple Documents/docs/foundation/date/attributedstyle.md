---
title: "Date.AttributedStyle"
path: /documentation/foundation/date/attributedstyle
url: https://developer.apple.com/documentation/foundation/date/attributedstyle
kind: struct
module: Foundation
platforms: "iOS 15.0+ (deprecated 18.0), iPadOS 15.0+ (deprecated 18.0), Mac Catalyst 15.0+ (deprecated 18.0), macOS 12.0+ (deprecated 15.0), tvOS 15.0+ (deprecated 18.0), visionOS 1.0+, watchOS 8.0+ (deprecated 11.0)"
---

# Date.AttributedStyle

*Structure*

A structure that creates a locale-appropriate attributed string representation of a date instance.

**Availability:** iOS 15.0+ (deprecated 18.0), iPadOS 15.0+ (deprecated 18.0), Mac Catalyst 15.0+ (deprecated 18.0), macOS 12.0+ (deprecated 15.0), tvOS 15.0+ (deprecated 18.0), visionOS 1.0+, watchOS 8.0+ (deprecated 11.0)

```swift
struct AttributedStyle
```

## Overview

Use a [`Date.FormatStyle`](formatstyle.md) instance to customize the lexical representation of a date as a string. Use the format style’s [`attributed`](formatstyle/attributed-swift.property.md) property to customize the visual representation of the date as a string. Attributed strings can represent the subcomponent characters, words, and phrases of a string with a custom combination of font size, weight, and color.

For example, the function below uses a date format style to create a custom lexical representation of a date, then retrieves an attributed string representation of the same date and applies a visual emphasis to the year component of the date.

```swift
// Applies visual emphasis to the year component of a formatted attributed date string.
private func makeAttributedString() -> AttributedString {
    let date = Date()
    let formatStyle = Date.FormatStyle(date: .abbreviated, time: .standard)
    var attributedString = formatStyle.attributed.format(date)
    for run in attributedString.runs {
        if let dateFieldAttribute = run.attributes.foundation.dateField,
           dateFieldAttribute == .year {
            // When you find a year, change its attributes.
            attributedString[run.range].inlinePresentationIntent = [.emphasized, .stronglyEmphasized]
        }
    }
    return attributedString
}
```

The expression `formatStyle.attributed.format(date)` above creates an attributed string representation of the date. This assigns instances of the [`AttributeScopes.FoundationAttributes.DateFieldAttribute`](../attributescopes/foundationattributes/datefieldattribute.md) to indicate ranges of the string that represent different date fields. The example then loops over the [`runs`](../attributedstringprotocol/runs.md) of the attributed string to find any run with the [`AttributeScopes.FoundationAttributes.DateFieldAttribute.Field.year`](../attributescopes/foundationattributes/datefieldattribute/field/year.md) attribute. When it finds one, it adds the [`inlinePresentationIntent`](../attributescopes/foundationattributes/inlinepresentationintent.md) attributes [`emphasized`](../inlinepresentationintent/emphasized.md) and [`stronglyEmphasized`](../inlinepresentationintent/stronglyemphasized.md).

The runs of the resulting attributed string have the following attributes:

| Run text | Attributes |
|---|---|
| `Mar` | [`AttributeScopes.FoundationAttributes.DateFieldAttribute.Field.month`](../attributescopes/foundationattributes/datefieldattribute/field/month.md) |
| `15` | [`AttributeScopes.FoundationAttributes.DateFieldAttribute.Field.day`](../attributescopes/foundationattributes/datefieldattribute/field/day.md) |
| `2022` | [`AttributeScopes.FoundationAttributes.DateFieldAttribute.Field.year`](../attributescopes/foundationattributes/datefieldattribute/field/year.md) ![](https://developer.apple.com/images/com.apple.foundation/spacer.png) [`emphasized`](../inlinepresentationintent/emphasized.md) ![](https://developer.apple.com/images/com.apple.foundation/spacer.png) [`stronglyEmphasized`](../inlinepresentationintent/stronglyemphasized.md) |
| `10` | [`AttributeScopes.FoundationAttributes.DateFieldAttribute.Field.hour`](../attributescopes/foundationattributes/datefieldattribute/field/hour.md) |
| `06` | [`AttributeScopes.FoundationAttributes.DateFieldAttribute.Field.minute`](../attributescopes/foundationattributes/datefieldattribute/field/minute.md) |
| `46` | [`AttributeScopes.FoundationAttributes.DateFieldAttribute.Field.second`](../attributescopes/foundationattributes/datefieldattribute/field/second.md) |
| `AM` | [`AttributeScopes.FoundationAttributes.DateFieldAttribute.Field.amPM`](../attributescopes/foundationattributes/datefieldattribute/field/ampm.md) |

If you create a SwiftUI [`Text`](../../swiftui/text.md) view with this attributed string, SwiftUI renders the combination of [`emphasized`](../inlinepresentationintent/emphasized.md) and [`stronglyEmphasized`](../inlinepresentationintent/stronglyemphasized.md) attributes as bold, italicized text, as seen in the following screenshot.

![A macOS window with a text view showing the current date and time. The year is displayed in bold, italicized text.](https://developer.apple.com/images/com.apple.foundation/media-3957719@2x.png)

## Topics

### Modifying a Date Attributed Style

- [`locale(_:)`](attributedstyle/locale(__)~845ef4.md) — Modifies the date attributed style to use the specified locale. *(deprecated)*

### Applying Date Attributed Styles

- [`format(_:)`](attributedstyle/format(__)~201f7f.md) — Creates a locale-aware attributed string representation from a date value. *(deprecated)*

### Comparing Date Attributed Styles

- [`==(_:_:)`](==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`FormatStyle`](../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Applying Visual Attributes to Dates

- [`attributed`](formatstyle/attributed-swift.property.md) — An attributed format style created from the date format style. *(deprecated)*
