---
title: "AppShortcutParameterPresentationSummaryString"
path: /documentation/appintents/appshortcutparameterpresentationsummarystring
url: https://developer.apple.com/documentation/appintents/appshortcutparameterpresentationsummarystring
kind: struct
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# AppShortcutParameterPresentationSummaryString

*Structure*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct AppShortcutParameterPresentationSummaryString<Intent, Value, Parameter, ParameterKeyPath> where Intent : AppIntent, Value : _IntentValue, Value : Sendable, Parameter : IntentParameter<Value>, ParameterKeyPath : KeyPath<Intent, Parameter>
```

## Topics

### Initializers

- [`init(_:)`](appshortcutparameterpresentationsummarystring/init(__)~00a2b9.md)

## Relationships

### Conforms To

- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringInterpolation`](../swift/expressiblebystringinterpolation.md) — A type that can be initialized by string interpolation with a string literal that includes expressions.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.

## See Also

### App Shortcut parameter presentation

- [`AppShortcutParameterPresentation`](appshortcutparameterpresentation.md) — Describes the presentation of an App Shortcut  for the provided parameter.
- [`AppShortcutParameterPresentationSummary`](appshortcutparameterpresentationsummary.md) — The summary of the presentation of an App Shortcut parameter.
- [`AppShortcutParameterPresentationTitle`](appshortcutparameterpresentationtitle.md) — A struct that represents the title of the presentation of an App Shortcut. *(deprecated)*
- [`AppShortcutParameterPresentationTitleString`](appshortcutparameterpresentationtitlestring.md) *(deprecated)*
