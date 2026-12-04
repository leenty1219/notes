---
title: "AppShortcutParameterPresentationSummary"
path: /documentation/appintents/appshortcutparameterpresentationsummary
url: https://developer.apple.com/documentation/appintents/appshortcutparameterpresentationsummary
kind: struct
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# AppShortcutParameterPresentationSummary

*Structure*

The summary of the presentation of an App Shortcut parameter.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct AppShortcutParameterPresentationSummary<Intent, Value, Parameter, ParameterKeyPath> where Intent : AppIntent, Value : _IntentValue, Value : Sendable, Parameter : IntentParameter<Value>, ParameterKeyPath : KeyPath<Intent, Parameter>
```

## Overview

Make sure to provide a summary string that includes the parameter in the interpolation; for example, `"Call \(\.$person)"`.

## Topics

### Initializers

- [`init(_:table:)`](appshortcutparameterpresentationsummary/init(__table_)~b86a6d.md) — Initializes a presentation summary with the specified parameters.

## See Also

### App Shortcut parameter presentation

- [`AppShortcutParameterPresentation`](appshortcutparameterpresentation.md) — Describes the presentation of an App Shortcut  for the provided parameter.
- [`AppShortcutParameterPresentationSummaryString`](appshortcutparameterpresentationsummarystring.md)
- [`AppShortcutParameterPresentationTitle`](appshortcutparameterpresentationtitle.md) — A struct that represents the title of the presentation of an App Shortcut. *(deprecated)*
- [`AppShortcutParameterPresentationTitleString`](appshortcutparameterpresentationtitlestring.md) *(deprecated)*
