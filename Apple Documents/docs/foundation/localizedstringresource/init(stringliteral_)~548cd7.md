---
title: "init(stringLiteral:)"
path: /documentation/foundation/localizedstringresource/init(stringliteral:)
url: https://developer.apple.com/documentation/foundation/localizedstringresource/init(stringliteral:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(stringLiteral:)

*Initializer*

Creates a localized string resource from the specified string literal.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(stringLiteral value: String)
```

## Parameters

- `value`: The key to use when looking up a localized value.

## Discussion

This initializer uses the default values from `LocalizedStringResource/init(_:table:locale:bundle:comment:)` for the `table`, `locale`, `bundle`, and `comment`.

## See Also

### Creating a localized string resource from literal values

- [`init(stringInterpolation:)`](init(stringinterpolation_)~d4816d.md) — Creates a localized string resource from the given string interpolation.
