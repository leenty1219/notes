---
title: "IntentDeprecation"
path: /documentation/appintents/intentdeprecation
url: https://developer.apple.com/documentation/appintents/intentdeprecation
kind: struct
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# IntentDeprecation

*Structure*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct IntentDeprecation<ReplacementIntent> where ReplacementIntent : AppIntent
```

## Topics

### Initializers

- [`init(message:)`](intentdeprecation/init(message_)~f93749.md)
- [`init(message:replacedBy:)`](intentdeprecation/init(message_replacedby_)~07579d.md)
- [`init(replacedBy:)`](intentdeprecation/init(replacedby_)~2b4384.md)

### Instance Properties

- [`message`](intentdeprecation/message.md) — A short, localized, human-readable string that describes the deprecation of this intent using sentence case and followed by a period.
- [`replacedBy`](intentdeprecation/replacedby.md) — Optionally, the AppIntent that replaces this one. Note: This is used by the Shortcuts app to help the user find the new AppIntent to use.

## See Also

### Intent-related data

- [`IntentModes`](intentmodes.md) — A set of options you use to configure the runtime behavior of an app intent.
- [`IntentSystemContext`](intentsystemcontext.md) — Contextual information that the system provides while it performs an app intent.
- [`IntentDescription`](intentdescription.md) — The human-readable description and metadata for an app intent.
- [`IntentDialog`](intentdialog.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`IntentProjection`](intentprojection.md) — Projections for an app intent that returns non-optional values for parameters.
