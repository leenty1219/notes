---
title: "init(localized:)"
path: /documentation/foundation/attributedstring/init(localized:)
url: https://developer.apple.com/documentation/foundation/attributedstring/init(localized:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(localized:)

*Initializer*

Creates a localized attributed string from a localized string resource.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(localized resource: LocalizedStringResource)
```

## Parameters

- `resource`: A [`LocalizedStringResource`](../localizedstringresource.md) that provides the localization key, table, bundle, and locale.

## Discussion

Call this initializer to look up the localization indicated by `resource`. Alter the resource’s [`locale`](../localizedstringresource/locale.md) prior to calling this method if you want to localize this string in a different locale than the process that created the [`LocalizedStringResource`](../localizedstringresource.md).

The attributed string contains attributes of type [`AttributeScopes.FoundationAttributes.LocalizedStringArgumentAttributes`](../attributescopes/foundationattributes/localizedstringargumentattributes-swift.struct.md) to indicate runs containing formatted text, such as localized numbers or dates. Access these attributes with the attribute key [`localizedNumericArgument`](../attributescopes/foundationattributes/localizedstringargumentattributes-swift.struct/localizednumericargument.md) or [`localizedDateArgument`](../attributescopes/foundationattributes/localizedstringargumentattributes-swift.struct/localizeddateargument.md).

## See Also

### Creating a Localized Attributed String

- [`init(localized:options:table:bundle:locale:comment:)`](init(localized_options_table_bundle_locale_comment_)-8dlnl~2326a9.md) — Creates an attributed string by looking up a localized string from the app’s bundle.
- [`init(localized:options:table:bundle:locale:comment:including:)`](init(localized_options_table_bundle_locale_comment_including_)-8uknv~ac816a.md) — Creates an attributed string by looking up a localized string from the app’s bundle, including an attribute scope.
- [`init(localized:options:table:bundle:locale:comment:including:)`](init(localized_options_table_bundle_locale_comment_including_)-5jzpg~4b70e6.md) — Creates an attributed string by looking up a localized string from the app’s bundle, including an attribute scope that a key path identifies.
- [`String.LocalizationValue`](../../swift/string/localizationvalue.md) — A reference to a localizable string, with optional string interpolation.
- [`AttributedString.FormattingOptions`](formattingoptions.md) — Options that affect the handling of attributes.
- [`init(localized:including:)`](init(localized_including_)-2xebo~736c96.md) — Creates a localized attributed string from a localized string resource, including an attribute scope.
- [`init(localized:including:)`](init(localized_including_)-15xc5~615efe.md) — Creates a localized attributed string from a localized string resource, including an attribute scope that a key path identifies.
- [`LocalizedStringResource`](../localizedstringresource.md) — A reference to a localizable string, accessible from another process.
