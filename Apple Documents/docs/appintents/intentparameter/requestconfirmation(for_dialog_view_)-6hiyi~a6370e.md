---
title: "requestConfirmation(for:dialog:view:)"
path: /documentation/appintents/intentparameter/requestconfirmation(for:dialog:view:)-6hiyi
url: https://developer.apple.com/documentation/appintents/intentparameter/requestconfirmation(for:dialog:view:)-6hiyi
kind: method
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# requestConfirmation(for:dialog:view:)

*Instance Method*

Use `requestConfirmation` when you need to the ask user to confirm the parameter value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final func requestConfirmation<ViewType>(for itemToConfirm: Value.ValueType, dialog: IntentDialog? = nil, view: ViewType) async throws -> Bool where ViewType : View
```

## Parameters

- `itemToConfirm`: The items to be presented to the user for confirmation
- `dialog`: A custom dialog that may be used when prompting the user for the value
- `view`: A view to display when requesting confirmation.

## See Also

### Requesting confirmation

- [`requestConfirmation(for:dialog:)`](requestconfirmation(for_dialog_)~2d9d51.md) — Request that the user confirm the parameter value.
- [`requestConfirmation(for:dialog:view:)`](requestconfirmation(for_dialog_view_)-9z0pe~4f493c.md) — Use `requestConfirmation` when you need to the ask user to confirm the parameter value.
