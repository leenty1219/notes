---
title: "identifier(_:from:)"
path: /documentation/foundation/locale/identifier(_:from:)
url: https://developer.apple.com/documentation/foundation/locale/identifier(_:from:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# identifier(_:from:)

*Type Method*

Returns the identifier conforming to the specified standard for the specified string.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func identifier(_ type: Locale.IdentifierType, from string: String) -> String
```

## Parameters

- `type`: The identifier type used by `string`, such as [`Locale.IdentifierType.icu`](identifiertype/icu.md) or [`Locale.IdentifierType.bcp47`](identifiertype/bcp47.md).
- `string`: An identifier string that complies with the standard indicated by `type`.

## Return Value

A locale identifier.

## See Also

### Converting between identifiers

- [`canonicalIdentifier(from:)`](canonicalidentifier(from_)~82cf21.md) — Returns a canonical identifier from the given string.
- [`components(fromIdentifier:)`](components(fromidentifier_)~6a7ec9.md) — Returns a dictionary that splits an identifier into its component pieces. *(deprecated)*
- [`identifier(fromComponents:)`](identifier(fromcomponents_)~3a765a.md) — Constructs an identifier from a dictionary of components.
- [`Locale.IdentifierType`](identifiertype.md) — A type that indicates the standard that defines a locale’s identifier.
- [`canonicalLanguageIdentifier(from:)`](canonicallanguageidentifier(from_)~5569e5.md) — Returns a canonical language identifier from the given string.
- [`identifier(fromWindowsLocaleCode:)`](identifier(fromwindowslocalecode_)~eb71be.md) — Returns the locale identifier from a given Windows locale code, or `nil` if it could not be converted.
- [`windowsLocaleCode(fromIdentifier:)`](windowslocalecode(fromidentifier_)~7aa9eb.md) — Returns the Windows locale code from a given identifier, or `nil` if it could not be converted.
