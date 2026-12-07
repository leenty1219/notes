---
title: "canonicalLanguageIdentifier(from:)"
path: /documentation/foundation/nslocale/canonicallanguageidentifier(from:)
url: https://developer.apple.com/documentation/foundation/nslocale/canonicallanguageidentifier(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# canonicalLanguageIdentifier(from:)

*Type Method*

Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func canonicalLanguageIdentifier(from string: String) -> String
```

## Parameters

- `string`: A string representation of an arbitrary locale identifier.

## Return Value

A string that represents the canonical language identifier for the specified arbitrary locale identifier.

## See Also

### Converting Between Identifiers

- [`canonicalLocaleIdentifier(from:)`](canonicallocaleidentifier(from_)~45db72.md) — Returns the canonical identifier for a given locale identification string.
- [`components(fromLocaleIdentifier:)`](components(fromlocaleidentifier_)~6a7144.md) — Returns a dictionary that is the result of parsing a locale ID.
- [`localeIdentifier(fromComponents:)`](localeidentifier(fromcomponents_)~816667.md) — Returns a locale identifier from the components specified in a given dictionary.
- [`localeIdentifier(fromWindowsLocaleCode:)`](localeidentifier(fromwindowslocalecode_)~c14f64.md) — Returns a locale identifier from a Windows locale code.
- [`windowsLocaleCode(fromLocaleIdentifier:)`](windowslocalecode(fromlocaleidentifier_)~89c109.md) — Returns a Window locale code from the locale identifier.
