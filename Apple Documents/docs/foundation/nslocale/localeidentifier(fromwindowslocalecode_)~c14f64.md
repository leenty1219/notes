---
title: "localeIdentifier(fromWindowsLocaleCode:)"
path: /documentation/foundation/nslocale/localeidentifier(fromwindowslocalecode:)
url: https://developer.apple.com/documentation/foundation/nslocale/localeidentifier(fromwindowslocalecode:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localeIdentifier(fromWindowsLocaleCode:)

*Type Method*

Returns a locale identifier from a Windows locale code.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func localeIdentifier(fromWindowsLocaleCode lcid: UInt32) -> String?
```

## Parameters

- `lcid`: The Windows locale code.

## Return Value

The locale identifier.

## See Also

### Converting Between Identifiers

- [`canonicalLocaleIdentifier(from:)`](canonicallocaleidentifier(from_)~45db72.md) — Returns the canonical identifier for a given locale identification string.
- [`components(fromLocaleIdentifier:)`](components(fromlocaleidentifier_)~6a7144.md) — Returns a dictionary that is the result of parsing a locale ID.
- [`localeIdentifier(fromComponents:)`](localeidentifier(fromcomponents_)~816667.md) — Returns a locale identifier from the components specified in a given dictionary.
- [`canonicalLanguageIdentifier(from:)`](canonicallanguageidentifier(from_)~5569e5.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`windowsLocaleCode(fromLocaleIdentifier:)`](windowslocalecode(fromlocaleidentifier_)~89c109.md) — Returns a Window locale code from the locale identifier.
