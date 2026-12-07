---
title: "Locale.IdentifierType"
path: /documentation/foundation/locale/identifiertype
url: https://developer.apple.com/documentation/foundation/locale/identifiertype
kind: enum
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Locale.IdentifierType

*Enumeration*

A type that indicates the standard that defines a locale’s identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum IdentifierType
```

## Topics

### Standard Identifier Types

- [`Locale.IdentifierType.icu`](identifiertype/icu.md) — The type of identifiers that follow ICU (International Components for Unicode) conventions.
- [`Locale.IdentifierType.cldr`](identifiertype/cldr.md) — The type of identifiers that follow CLDR (Common Locale Data Repository) conventions.
- [`Locale.IdentifierType.bcp47`](identifiertype/bcp47.md) — The type of BCP 47 language identifiers.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Converting between identifiers

- [`canonicalIdentifier(from:)`](canonicalidentifier(from_)~82cf21.md) — Returns a canonical identifier from the given string.
- [`components(fromIdentifier:)`](components(fromidentifier_)~6a7ec9.md) — Returns a dictionary that splits an identifier into its component pieces. *(deprecated)*
- [`identifier(fromComponents:)`](identifier(fromcomponents_)~3a765a.md) — Constructs an identifier from a dictionary of components.
- [`identifier(_:from:)`](identifier(__from_)~771856.md) — Returns the identifier conforming to the specified standard for the specified string.
- [`canonicalLanguageIdentifier(from:)`](canonicallanguageidentifier(from_)~5569e5.md) — Returns a canonical language identifier from the given string.
- [`identifier(fromWindowsLocaleCode:)`](identifier(fromwindowslocalecode_)~eb71be.md) — Returns the locale identifier from a given Windows locale code, or `nil` if it could not be converted.
- [`windowsLocaleCode(fromIdentifier:)`](windowslocalecode(fromidentifier_)~7aa9eb.md) — Returns the Windows locale code from a given identifier, or `nil` if it could not be converted.
