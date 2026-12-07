---
title: "canonicalLocaleIdentifier(from:)"
path: /documentation/foundation/nslocale/canonicallocaleidentifier(from:)
url: https://developer.apple.com/documentation/foundation/nslocale/canonicallocaleidentifier(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# canonicalLocaleIdentifier(from:)

*Type Method*

Returns the canonical identifier for a given locale identification string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func canonicalLocaleIdentifier(from string: String) -> String
```

## Parameters

- `string`: A locale identification string.

## Return Value

The canonical identifier for an the locale identified by `string`.

## See Also

### Converting Between Identifiers

- [`components(fromLocaleIdentifier:)`](components(fromlocaleidentifier_)~6a7144.md) — Returns a dictionary that is the result of parsing a locale ID.
- [`localeIdentifier(fromComponents:)`](localeidentifier(fromcomponents_)~816667.md) — Returns a locale identifier from the components specified in a given dictionary.
- [`canonicalLanguageIdentifier(from:)`](canonicallanguageidentifier(from_)~5569e5.md) — Returns a canonical language identifier by mapping an arbitrary locale identification string to the canonical identifier.
- [`localeIdentifier(fromWindowsLocaleCode:)`](localeidentifier(fromwindowslocalecode_)~c14f64.md) — Returns a locale identifier from a Windows locale code.
- [`windowsLocaleCode(fromLocaleIdentifier:)`](windowslocalecode(fromlocaleidentifier_)~89c109.md) — Returns a Window locale code from the locale identifier.
