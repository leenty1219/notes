---
title: "init(_:intent:)"
path: /documentation/swiftui/button/init(_:intent:)
url: https://developer.apple.com/documentation/swiftui/button/init(_:intent:)
kind: init
module: AppIntents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+"
---

# init(_:intent:)

*Initializer*

Creates a button that performs an `AppIntent` and generates its label from a localized string key.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, watchOS 10.0+

```swift
nonisolated init(_ titleKey: LocalizedStringKey, intent: some AppIntent)
```

## Parameters

- `titleKey`: The key for the button’s localized title, that describes the purpose of the button’s `intent`.
- `intent`: The `AppIntent` to execute.

## Discussion

This initializer creates a [`Text`](../text.md) view on your behalf, and treats the localized key similar to [`init(_:tableName:bundle:comment:)`](../text/init(__tablename_bundle_comment_)~5804c5.md). See [`Text`](../text.md) for more information about localizing strings.

To initialize a button with a string variable, use [`init(_:intent:)`](init(__intent_)~4aac8a.md) instead.

## See Also

### Creating a button to perform an App Intent

- [`init(intent:label:)`](init(intent_label_)~e0820d.md) — Creates a button that performs an `AppIntent`.
- [`init(_:role:intent:)`](init(__role_intent_)~4c6434.md) — Creates a button with a specified role that performs an `AppIntent` and generates its label from a string.
- [`init(role:intent:label:)`](init(role_intent_label_)~30a4df.md) — Creates a button with a specified role that performs an `AppIntent`.
- [`init(_:image:role:intent:)`](init(__image_role_intent_)~da2014.md) — Creates a button with a specified role that generates its label from a string and an image resource.
- [`init(_:systemImage:role:intent:)`](init(__systemimage_role_intent_)~e0ec25.md) — Creates a button with a specified role that generates its label from a string and a system image.
