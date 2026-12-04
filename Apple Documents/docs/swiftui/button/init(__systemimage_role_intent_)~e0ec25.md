---
title: "init(_:systemImage:role:intent:)"
path: /documentation/swiftui/button/init(_:systemimage:role:intent:)
url: https://developer.apple.com/documentation/swiftui/button/init(_:systemimage:role:intent:)
kind: init
module: AppIntents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+"
---

# init(_:systemImage:role:intent:)

*Initializer*

Creates a button with a specified role that generates its label from a string and a system image.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+

```swift
nonisolated init(_ title: some StringProtocol, systemImage: String, role: ButtonRole? = nil, intent: some AppIntent)
```

## Parameters

- `title`: A string that describes the purpose of the button’s `intent`.
- `systemImage`: The name of the image resource to lookup.
- `role`: An optional semantic role describing the button. A value of `nil` means that the button doesn’t have an assigned role.
- `intent`: The `AppIntent` to execute.

## Discussion

This initializer creates a [`Label`](../label.md) view on your behalf, and treats the title similar to [`init(_:)`](../text/init(__)-9d1g4~29c280.md). See [`Text`](../text.md) for more information about localizing strings.

## See Also

### Creating a button to perform an App Intent

- [`init(_:intent:)`](init(__intent_)~4aac8a.md) — Creates a button that performs an `AppIntent` and generates its label from a localized string key.
- [`init(intent:label:)`](init(intent_label_)~e0820d.md) — Creates a button that performs an `AppIntent`.
- [`init(_:role:intent:)`](init(__role_intent_)~4c6434.md) — Creates a button with a specified role that performs an `AppIntent` and generates its label from a string.
- [`init(role:intent:label:)`](init(role_intent_label_)~30a4df.md) — Creates a button with a specified role that performs an `AppIntent`.
- [`init(_:image:role:intent:)`](init(__image_role_intent_)~da2014.md) — Creates a button with a specified role that generates its label from a string and an image resource.
