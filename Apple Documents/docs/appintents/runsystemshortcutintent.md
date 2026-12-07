---
title: "RunSystemShortcutIntent"
path: /documentation/appintents/runsystemshortcutintent
url: https://developer.apple.com/documentation/appintents/runsystemshortcutintent
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# RunSystemShortcutIntent

*Structure*

An app intent you use in widgets to open another app or perform an App Shortcut, custom shortcut, or system action.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
struct RunSystemShortcutIntent
```

## Overview

Only use `RunSystemShortcutIntent` to initialize a [`Button`](../swiftui/button.md) with the [`init(_:intent:)`](../swiftui/button/init(__intent_)~4aac8a.md) initializer and place the button in a widget. The run system shortcut intent doesn’t provide functionality in other contexts.

When a person configures the widget, they choose the button’s action. It can:

- Open another installed app.
- Perform an App Shortcut.
- Perform a custom shortcut a person creates in Shortcuts.
- Perform a system action.

The following example shows how an app offers a widget that allows people to launch another app from a button:

```swift
import SwiftUI
import WidgetKit
import AppIntents

struct LauncherWidgetConfigurationIntent: WidgetConfigurationIntent {
    static var title: LocalizedStringResource { "Launcher Widget" }
    static var description: IntentDescription { "Widget that runs a shortcut or opens an app" }

    @Parameter(title: "Action")
    var shortcut: SystemShortcut
}

struct LauncherWidget: Widget {
    let kind: String = "LauncherWidget"

    var body: some WidgetConfiguration {
        AppIntentConfiguration(
            kind: kind,
            intent: LauncherWidgetConfigurationIntent.self,
            provider: Provider()
        ) { entry in
            Button(
                intent: RunSystemShortcutIntent(shortcut: entry.configuration.shortcut)
            ) {
                VStack {
                    Image(systemName: "play.fill")
                        .font(.largeTitle)
                    Text(entry.configuration.shortcut.displayRepresentation.title)
                        .font(.caption)
                }
            }
        }
    }
}
```

The `RunSystemShortcutIntent` represents a person’s chosen action when they configure your widget and it provides metadata the system needs for the widget’s configuration UI. It doesn’t provide your widget or app with access to a shortcut’s actions, parameters, or implementation details. If a custom shortcut or App Shortcut requires an interaction, for example, if it prompts a person for input, the system may open the Shortcuts app to perform the intent.

## Topics

### Creating the intent

- [`init(shortcut:)`](runsystemshortcutintent/init(shortcut_)~31a477.md) — Creates an intent that performs a person’s configured action.
- [`SystemShortcut`](systemshortcut.md) — An opaque reference to a user-configured action for use in a widget button.

### Initializers

- [`init()`](runsystemshortcutintent/init().md) — Creates an intent that performs a person’s configured action.

### Instance Methods

- [`perform()`](runsystemshortcutintent/perform().md) — Performs a widget’s configured action, like opening another app or performing an App Shortcut, custom shortcut, or system action.

### Type Properties

- [`persistentIdentifier`](runsystemshortcutintent/persistentidentifier.md) — The string that identifies the intent.
- [`title`](runsystemshortcutintent/title.md) — The localized string that describes the intent’s functionality.

## Relationships

### Conforms To

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Controls, widgets, and Live Activities

- [`ControlConfigurationIntent`](controlconfigurationintent.md) — An interface for configuring a Control Center module.
- [`LiveActivityIntent`](liveactivityintent.md) — An intent that starts, pauses, or otherwise modifies a Live Activity when it runs.
- [`WidgetConfigurationIntent`](widgetconfigurationintent.md) — An interface for configuring a WidgetKit widget.
