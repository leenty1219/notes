---
title: "init(_:systemImage:action:)"
path: /documentation/swiftui/button/init(_:systemimage:action:)
url: https://developer.apple.com/documentation/swiftui/button/init(_:systemimage:action:)
kind: init
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(_:systemImage:action:)

*Initializer*

Creates a button that generates its label from a localized string key and system image name.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
@export(implementation) nonisolated init(_ titleKey: LocalizedStringKey, systemImage: String, action: @escaping @MainActor () -> Void)
```

## Parameters

- `titleKey`: The key for the button’s localized title, that describes the purpose of the button’s `action`.
- `systemImage`: The name of the image resource to lookup.
- `action`: The action to perform when the user triggers the button.

## Mentioned in

- [Populating SwiftUI menus with adaptive controls](../populating-swiftui-menus-with-adaptive-controls.md)

## Discussion

This initializer creates a [`Label`](../label.md) view on your behalf, and treats the localized key similar to [`init(_:tableName:bundle:comment:)`](../text/init(__tablename_bundle_comment_)~5804c5.md). See [`Text`](../text.md) for more information about localizing strings.

## See Also

### Creating a button

- [`init(action:label:)`](init(action_label_)~df1f87.md) — Creates a button that displays a custom label.
- [`init(_:action:)`](init(__action_)~71ca05.md) — Creates a button that generates its label from a localized string resource.
- [`init(_:image:action:)`](init(__image_action_)~cc1ba2.md) — Creates a button that generates its label from a localized string resource and image resource.
