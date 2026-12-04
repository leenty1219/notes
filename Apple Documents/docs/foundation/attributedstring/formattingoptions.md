---
title: "AttributedString.FormattingOptions"
path: /documentation/foundation/attributedstring/formattingoptions
url: https://developer.apple.com/documentation/foundation/attributedstring/formattingoptions
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.FormattingOptions

*Structure*

Options that affect the handling of attributes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct FormattingOptions
```

## Topics

### Creating Formatting Options

- [`init()`](init().md) — Creates an empty attributed string.
- [`init(_:)`](init(__)-1fru0~6d5309.md) — Creates a value-type attributed string from a reference type.
- [`init(_:)`](init(__)-8tnoq~16c19a.md) — Creates an attributed string from an attributed substring.

### Using Defined Formatting Options

- [`applyReplacementIndexAttribute`](formattingoptions/applyreplacementindexattribute.md) — An option to add an attribute that marks replacements in localized strings.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Creating a Localized Attributed String

- [`init(localized:options:table:bundle:locale:comment:)`](init(localized_options_table_bundle_locale_comment_)-8dlnl~2326a9.md) — Creates an attributed string by looking up a localized string from the app’s bundle.
- [`init(localized:options:table:bundle:locale:comment:including:)`](init(localized_options_table_bundle_locale_comment_including_)-8uknv~ac816a.md) — Creates an attributed string by looking up a localized string from the app’s bundle, including an attribute scope.
- [`init(localized:options:table:bundle:locale:comment:including:)`](init(localized_options_table_bundle_locale_comment_including_)-5jzpg~4b70e6.md) — Creates an attributed string by looking up a localized string from the app’s bundle, including an attribute scope that a key path identifies.
- [`String.LocalizationValue`](../../swift/string/localizationvalue.md) — A reference to a localizable string, with optional string interpolation.
- [`init(localized:)`](init(localized_)~bfc78a.md) — Creates a localized attributed string from a localized string resource.
- [`init(localized:including:)`](init(localized_including_)-2xebo~736c96.md) — Creates a localized attributed string from a localized string resource, including an attribute scope.
- [`init(localized:including:)`](init(localized_including_)-15xc5~615efe.md) — Creates a localized attributed string from a localized string resource, including an attribute scope that a key path identifies.
- [`LocalizedStringResource`](../localizedstringresource.md) — A reference to a localizable string, accessible from another process.
