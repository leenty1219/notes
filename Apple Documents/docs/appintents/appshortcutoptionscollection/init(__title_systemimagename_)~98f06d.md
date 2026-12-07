---
title: "init(_:title:systemImageName:)"
path: /documentation/appintents/appshortcutoptionscollection/init(_:title:systemimagename:)
url: https://developer.apple.com/documentation/appintents/appshortcutoptionscollection/init(_:title:systemimagename:)
kind: init
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# init(_:title:systemImageName:)

*Initializer*

Initializes a collection of options for App Shortcuts with the specified parameters.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
init(_ dynamicOptionsProvider: Provider, title: LocalizedStringResource, systemImageName: String? = nil)
```

## Parameters

- `dynamicOptionsProvider`: The object that provides the dynamic options for an App Shortcut.
- `title`: A localized string that represents the title for the collection of dynamic options in the Shortcuts app.
- `systemImageName`: The name of the system image for the collection of App Shortcuts.
