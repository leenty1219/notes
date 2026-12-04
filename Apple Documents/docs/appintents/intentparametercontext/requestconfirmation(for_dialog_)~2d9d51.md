---
title: "requestConfirmation(for:dialog:)"
path: /documentation/appintents/intentparametercontext/requestconfirmation(for:dialog:)
url: https://developer.apple.com/documentation/appintents/intentparametercontext/requestconfirmation(for:dialog:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# requestConfirmation(for:dialog:)

*Instance Method*

Use `requestConfirmation` when you need to the ask user to confirm the parameter value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func requestConfirmation(for itemToConfirm: Value.ValueType, dialog: IntentDialog? = nil) async throws -> Bool
```

## Parameters

- `itemToConfirm`: The items to be presented to the user for confirmation
- `dialog`: A custom dialog that may be used when prompting the user for the value

## Return Value

Whether or not the user confirmed the value
