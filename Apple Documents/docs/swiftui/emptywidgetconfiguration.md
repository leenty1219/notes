---
title: "EmptyWidgetConfiguration"
path: /documentation/swiftui/emptywidgetconfiguration
url: https://developer.apple.com/documentation/swiftui/emptywidgetconfiguration
kind: struct
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+, watchOS 9.0+"
---

# EmptyWidgetConfiguration

*Structure*

An empty widget configuration.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen nonisolated struct EmptyWidgetConfiguration
```

## Topics

### Creating a configuration

- [`init()`](emptywidgetconfiguration/init().md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`WidgetConfiguration`](widgetconfiguration.md) — A type that describes a widget’s content.

## See Also

### Creating widgets

- [Building Widgets Using WidgetKit and SwiftUI](../widgetkit/building-widgets-using-widgetkit-and-swiftui.md) — Create widgets to show your app’s content on the Home screen, with custom intents for user-customizable settings.
- [Creating a widget extension](../widgetkit/creating-a-widget-extension.md) — Display your app’s content in a convenient, informative widget on various devices.
- [Keeping a widget up to date](../widgetkit/keeping-a-widget-up-to-date.md) — Plan your widget’s timeline to show timely, relevant information using dynamic views, and update the timeline when things change.
- [Making a configurable widget](../widgetkit/making-a-configurable-widget.md) — Give people the option to customize their widgets by adding a custom app intent to your project.
- [`Widget`](widget.md) — The configuration and content of a widget to display on the Home screen or in Notification Center.
- [`WidgetBundle`](widgetbundle.md) — A container used to expose multiple widgets from a single widget extension.
- [`LimitedAvailabilityConfiguration`](limitedavailabilityconfiguration.md) — A type-erased widget configuration.
- [`WidgetConfiguration`](widgetconfiguration.md) — A type that describes a widget’s content.
