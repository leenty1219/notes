---
title: "identifier(fromComponents:)"
path: /documentation/foundation/locale/identifier(fromcomponents:)
url: https://developer.apple.com/documentation/foundation/locale/identifier(fromcomponents:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# identifier(fromComponents:)

*Type Method*

Constructs an identifier from a dictionary of components.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static func identifier(fromComponents components: [String : String]) -> String
```

## See Also

### Converting between identifiers

- [`canonicalIdentifier(from:)`](canonicalidentifier(from_)~82cf21.md) — Returns a canonical identifier from the given string.
- [`components(fromIdentifier:)`](components(fromidentifier_)~6a7ec9.md) — Returns a dictionary that splits an identifier into its component pieces. *(deprecated)*
- [`identifier(_:from:)`](identifier(__from_)~771856.md) — Returns the identifier conforming to the specified standard for the specified string.
- [`Locale.IdentifierType`](identifiertype.md) — A type that indicates the standard that defines a locale’s identifier.
- [`canonicalLanguageIdentifier(from:)`](canonicallanguageidentifier(from_)~5569e5.md) — Returns a canonical language identifier from the given string.
- [`identifier(fromWindowsLocaleCode:)`](identifier(fromwindowslocalecode_)~eb71be.md) — Returns the locale identifier from a given Windows locale code, or `nil` if it could not be converted.
- [`windowsLocaleCode(fromIdentifier:)`](windowslocalecode(fromidentifier_)~7aa9eb.md) — Returns the Windows locale code from a given identifier, or `nil` if it could not be converted.
