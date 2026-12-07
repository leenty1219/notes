---
title: "donate(result:)"
path: /documentation/appintents/appintent/donate(result:)-9b25i
url: https://developer.apple.com/documentation/appintents/appintent/donate(result:)-9b25i
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# donate(result:)

*Instance Method*

Donates the app intent and a result to the system asynchronously.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@discardableResult func donate(result: some IntentResult) -> IntentDonationIdentifier
```

## Parameters

- `result`: The effective result of the intent. Use this parameter to specify the result your intent would have returned. For example, if the action opened another item, include a result with a related [`OpenIntent`](../openintent.md) type.

## Discussion

When someone interacts with your app’s interface, create an app intent for the interaction and call this method. Use this method when the result of the intent is also relevant, such as when the result of the action triggers another app intent. Donating intents helps the system predict future actions and improve the overall system experience. Don’t donate intents that the system creates during interactions with your app.

Call this method to donate the intent and result synchronously, which you might do if you’re not using Swift concurrency. The system ignores any exceptions it encounters during the donation process.

## See Also

### Donating the intent to the system

- [`donate()`](donate()-1e60c.md) — Donates the app intent to the system asynchronously.
- [`donate()`](donate()-jp6k.md) — Donates the app intent to the system.
- [`donate(result:)`](donate(result_)-36cia~5bd482.md) — Donates the app intent and a result to the system asynchronously.
- [`callAsFunction(donate:)`](callasfunction(donate_)-3qvbt~5b635e.md) — Runs the intent’s action after resolving any parameters, returns the resulting value, and optionally donates the intent to the system.
- [`callAsFunction(donate:)`](callasfunction(donate_)-7v1om~10b24a.md) — Runs the intent’s action after resolving any parameters, and optionally donates the intent to the system.
