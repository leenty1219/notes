---
title: "requestConfirmation()"
path: /documentation/appintents/appintent/requestconfirmation()
url: https://developer.apple.com/documentation/appintents/appintent/requestconfirmation()
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# requestConfirmation()

*Instance Method*

Displays a prompt that asks the person for confirmation before performing the app intent.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func requestConfirmation() async throws
```

## Discussion

Call this method before performing any work that might be destructive or unsafe. The method displays a prompt that asks the person to confirm or cancel the operation. The method returns normally if they confirm the operation, but throws an error if they cancel it.

## See Also

### Requesting confirmation

- [`requestConfirmation(conditions:actionName:dialog:)`](requestconfirmation(conditions_actionname_dialog_)~d3de4e.md) — Displays a confirmation prompt that includes the specified text and action details.
- [`requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:content:)`](requestconfirmation(conditions_actionname_dialog_showdialogasprompt_content_)~d0ea66.md) — Displays a confirmation prompt with an interactive snippet.
- [`requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:snippetIntent:)`](requestconfirmation(conditions_actionname_dialog_showdialogasprompt_snippetintent_)-3vewj~ee8378.md) — Displays a confirmation prompt that includes an interactive snippet.
- [`requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:snippetIntent:)`](requestconfirmation(conditions_actionname_dialog_showdialogasprompt_snippetintent_)-jxb8~635427.md) — Displays a confirmation prompt with an interactive snippet.
