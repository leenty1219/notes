---
title: "windowsLocaleCode(fromLocaleIdentifier:)"
path: /documentation/foundation/nslocale/windowslocalecode(fromlocaleidentifier:)
url: https://developer.apple.com/documentation/foundation/nslocale/windowslocalecode(fromlocaleidentifier:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# windowsLocaleCode(fromLocaleIdentifier:)

*Type Method*

Returns a Window locale code from the locale identifier.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func windowsLocaleCode(fromLocaleIdentifier localeIdentifier: String) -> UInt32
```

## Parameters

- `localeIdentifier`: The locale identifier.

## Return Value

The Windows locale code.

## See Also

### Converting Between Identifiers

- [`canonicalLocaleIdentifier(from:)`](canonicallocaleidentifier(from_)~45db72.md) — Returns the canonical identifier for a given locale identification string.
- [`components(fromLocaleIdentifier:)`](components(fromlocaleidentifier_)~6a7144.md) — Returns a dictionary that is the result of parsing a locale ID.
- [`localeIdentifier(fromComponents:)`](localeidentifier(fromcomponents_)~816667.md) — Returns a locale identifier from the components specified in a given dictionary.
- [`canonicalLanguageIdentifier(from:)`](canonicallanguageidentifier(from_)~5569e5.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`localeIdentifier(fromWindowsLocaleCode:)`](localeidentifier(fromwindowslocalecode_)~c14f64.md) — Returns a locale identifier from a Windows locale code.
