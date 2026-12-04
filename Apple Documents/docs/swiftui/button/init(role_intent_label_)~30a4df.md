---
title: "init(role:intent:label:)"
path: /documentation/swiftui/button/init(role:intent:label:)
url: https://developer.apple.com/documentation/swiftui/button/init(role:intent:label:)
kind: init
module: AppIntents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+"
---

# init(role:intent:label:)

*Initializer*

Creates a button with a specified role that performs an `AppIntent`.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+

```swift
nonisolated init(role: ButtonRole?, intent: some AppIntent, @ViewBuilder label: () -> Label)
```

## Parameters

- `role`: An optional semantic role describing the button. A value of `nil` means that the button doesn’t have an assigned role.
- `intent`: The `AppIntent` to execute.
- `label`: A view that describes the purpose of the button’s `action`.

## See Also

### Creating a button to perform an App Intent

- [`init(_:intent:)`](init(__intent_)~4aac8a.md) — Creates a button that performs an `AppIntent` and generates its label from a localized string key.
- [`init(intent:label:)`](init(intent_label_)~e0820d.md) — Creates a button that performs an `AppIntent`.
- [`init(_:role:intent:)`](init(__role_intent_)~4c6434.md) — Creates a button with a specified role that performs an `AppIntent` and generates its label from a string.
- [`init(_:image:role:intent:)`](init(__image_role_intent_)~da2014.md) — Creates a button with a specified role that generates its label from a string and an image resource.
- [`init(_:systemImage:role:intent:)`](init(__systemimage_role_intent_)~e0ec25.md) — Creates a button with a specified role that generates its label from a string and a system image.
