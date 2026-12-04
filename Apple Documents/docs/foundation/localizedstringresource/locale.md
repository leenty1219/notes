---
title: "locale"
path: /documentation/foundation/localizedstringresource/locale
url: https://developer.apple.com/documentation/foundation/localizedstringresource/locale
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# locale

*Instance Property*

The locale to use to look up the localized string from the string resource.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var locale: Locale
```

## Discussion

To perform localization in a different locale, change this value before passing it to a [`String`](../../swift/string.md) or [`AttributedString`](../attributedstring.md) initializer that takes a [`LocalizedStringResource`](../localizedstringresource.md).

## See Also

### Accessing resource properties

- [`key`](key.md) — The key to use to look up a localized string.
- [`defaultValue`](defaultvalue.md) — The resource’s default value.
- [`table`](table.md) — The name of the table containing the key-value pairs.
- [`bundle`](bundle.md) — The bundle containing the table’s strings file.
- [`LocalizedStringResource.BundleDescription`](bundledescription.md) — The location of a bundle to use for looking up localized strings, such as the main bundle, or a bundle at a specific file URL.
