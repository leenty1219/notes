---
title: "requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:snippetIntent:)"
path: /documentation/appintents/appintent/requestconfirmation(conditions:actionname:dialog:showdialogasprompt:snippetintent:)-jxb8
url: https://developer.apple.com/documentation/appintents/appintent/requestconfirmation(conditions:actionname:dialog:showdialogasprompt:snippetintent:)-jxb8
kind: method
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:snippetIntent:)

*Instance Method*

Displays a confirmation prompt with an interactive snippet.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@discardableResult func requestConfirmation<Snippet>(conditions: ConfirmationConditions = [], actionName: ConfirmationActionName = .`continue`, dialog: IntentDialog? = nil, showDialogAsPrompt: Bool = true, snippetIntent: Snippet) async throws -> Snippet.PerformResult.Value where Snippet : SnippetIntent, Snippet.PerformResult : ReturnsValue
```

## Parameters

- `conditions`: The conditions to check before asking for confirmation.
- `actionName`: The action associated with the request. The system puts the action name in the button that confirms the action.
- `dialog`: The localized text you want the confirmation request to display or speak.
- `showDialogAsPrompt`: `true` to include the contents of the `dialog` parameter in the confirmation interface. Specify `false` to omit the dialog from the interface.
- `snippetIntent`: The snippet to display in the confirmation interface.

## Return Value

The return value from the snippet.

## Discussion

Call this method when you want someone to confirm a particular choice. For example, call this method before someone performs an action that might be destructive or unsafe. The method displays a confirmation interface that includes the provided snippet and optional dialog text. The interface asks the person to confirm or cancel the operation, and returns normally if the person confirms the operation. If the person chooses the cancel option, the method throws an error.

The code that shows your snippet can potentially modify parameter values in your app intent type. After this function returns, retrieve the latest values from properties instead of relying on cached versions of that data.

## See Also

### Requesting confirmation

- [`requestConfirmation()`](requestconfirmation().md) — Displays a prompt that asks the person for confirmation before performing the app intent.
- [`requestConfirmation(conditions:actionName:dialog:)`](requestconfirmation(conditions_actionname_dialog_)~d3de4e.md) — Displays a confirmation prompt that includes the specified text and action details.
- [`requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:content:)`](requestconfirmation(conditions_actionname_dialog_showdialogasprompt_content_)~d0ea66.md) — Displays a confirmation prompt with an interactive snippet.
- [`requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:snippetIntent:)`](requestconfirmation(conditions_actionname_dialog_showdialogasprompt_snippetintent_)-3vewj~ee8378.md) — Displays a confirmation prompt that includes an interactive snippet.
