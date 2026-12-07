---
title: "AppShortcutOptionsCollection"
path: /documentation/appintents/appshortcutoptionscollection
url: https://developer.apple.com/documentation/appintents/appshortcutoptionscollection
kind: struct
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# AppShortcutOptionsCollection

*Structure*

Represents a collection of options for parameters of an App Shortcut.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct AppShortcutOptionsCollection<Provider> where Provider : DynamicOptionsProvider
```

## Topics

### Initializers

- [`init(_:title:systemImageName:)`](appshortcutoptionscollection/init(__title_systemimagename_)~98f06d.md) — Initializes a collection of options for App Shortcuts with the specified parameters.

## Relationships

### Conforms To

- [`AppShortcutOptionsCollectionProtocol`](appshortcutoptionscollectionprotocol.md)

## See Also

### App Shortcut options

- [`AppShortcutOptionsCollectionProtocol`](appshortcutoptionscollectionprotocol.md)
- [`AppShortcutOptionsCollectionSpecification`](appshortcutoptionscollectionspecification.md)
- [`AppShortcutOptionsCollectionSpecificationBuilder`](appshortcutoptionscollectionspecificationbuilder.md)
