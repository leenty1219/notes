---
title: "requestConfirmation(result:confirmationActionName:showPrompt:)"
path: /documentation/appintents/appintent/requestconfirmation(result:confirmationactionname:showprompt:)
url: https://developer.apple.com/documentation/appintents/appintent/requestconfirmation(result:confirmationactionname:showprompt:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# requestConfirmation(result:confirmationActionName:showPrompt:)

*Instance Method*

Requests user confirmation before performing the app intent.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func requestConfirmation<Result>(result: Result, confirmationActionName: ConfirmationActionName = .`continue`, showPrompt: Bool = true) async throws where Result : IntentResult
```

## Discussion

Use [`requestConfirmation(conditions:actionName:dialog:)`](requestconfirmation(conditions_actionname_dialog_)~d3de4e.md) or [`requestConfirmation(conditions:actionName:dialog:showDialogAsPrompt:content:)`](requestconfirmation(conditions_actionname_dialog_showdialogasprompt_content_)~d0ea66.md) instead.

## See Also

### Deprecated

- [`openAppWhenRun`](openappwhenrun.md) — A Boolean property that tells the system to consider the app intent even if its app is not in the foreground. *(deprecated)*
- [`requestConfirmation(output:confirmationActionName:showPrompt:)`](requestconfirmation(output_confirmationactionname_showprompt_)~a64d47.md) *(deprecated)*
