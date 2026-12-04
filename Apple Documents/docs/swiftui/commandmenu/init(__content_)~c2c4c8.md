---
title: "init(_:content:)"
path: /documentation/swiftui/commandmenu/init(_:content:)
url: https://developer.apple.com/documentation/swiftui/commandmenu/init(_:content:)
kind: init
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# init(_:content:)

*Initializer*

Creates a new menu with a localized name for a collection of app- specific commands, inserted in the standard location for app menus (after the View menu, in order with other menus declared without an explicit location).

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
@export(implementation) nonisolated init(_ name: LocalizedStringResource, @ContentBuilder content: () -> Content)
```
