---
title: "requestConfirmation(output:confirmationActionName:showPrompt:)"
path: /documentation/appintents/appintent/requestconfirmation(output:confirmationactionname:showprompt:)
url: https://developer.apple.com/documentation/appintents/appintent/requestconfirmation(output:confirmationactionname:showprompt:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# requestConfirmation(output:confirmationActionName:showPrompt:)

*Instance Method*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func requestConfirmation<Result>(output: Result, confirmationActionName: ConfirmationActionName = .`continue`, showPrompt: Bool = true) async throws where Result : IntentResult
```

## See Also

### Deprecated

- [`openAppWhenRun`](openappwhenrun.md) — A Boolean property that tells the system to consider the app intent even if its app is not in the foreground. *(deprecated)*
- [`requestConfirmation(result:confirmationActionName:showPrompt:)`](requestconfirmation(result_confirmationactionname_showprompt_)~1319a5.md) — Requests user confirmation before performing the app intent. *(deprecated)*
