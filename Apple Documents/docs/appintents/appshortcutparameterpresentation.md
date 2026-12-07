---
title: "AppShortcutParameterPresentation"
path: /documentation/appintents/appshortcutparameterpresentation
url: https://developer.apple.com/documentation/appintents/appshortcutparameterpresentation
kind: struct
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# AppShortcutParameterPresentation

*Structure*

Describes the presentation of an App Shortcut  for the provided parameter.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct AppShortcutParameterPresentation<Intent, Value, Parameter, ParameterKeyPath> where Intent : AppIntent, Value : _IntentValue, Value : Sendable, Parameter : IntentParameter<Value>, ParameterKeyPath : KeyPath<Intent, Parameter>
```

## Topics

### Initializers

- [`init(for:summary:optionsCollections:)`](appshortcutparameterpresentation/init(for_summary_optionscollections_)~b09739.md) — Creates an object that represents the App Shortcut with the specified parameters.

## See Also

### App Shortcut parameter presentation

- [`AppShortcutParameterPresentationSummary`](appshortcutparameterpresentationsummary.md) — The summary of the presentation of an App Shortcut parameter.
- [`AppShortcutParameterPresentationSummaryString`](appshortcutparameterpresentationsummarystring.md)
- [`AppShortcutParameterPresentationTitle`](appshortcutparameterpresentationtitle.md) — A struct that represents the title of the presentation of an App Shortcut. *(deprecated)*
- [`AppShortcutParameterPresentationTitleString`](appshortcutparameterpresentationtitlestring.md) *(deprecated)*
