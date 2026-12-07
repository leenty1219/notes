---
title: "perform()"
path: /documentation/appintents/runsystemshortcutintent/perform()
url: https://developer.apple.com/documentation/appintents/runsystemshortcutintent/perform()
kind: method
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# perform()

*Instance Method*

Performs a widget’s configured action, like opening another app or performing an App Shortcut, custom shortcut, or system action.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
func perform() async throws -> IntentResultContainer<Never, Never, Never, Never>
```

## Discussion

The system only performs the intent if it’s triggered by a button you place in widget. The intent doesn’t have any effect in other contexts.
