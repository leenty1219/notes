---
title: "donate()"
path: /documentation/appintents/appintent/donate()-jp6k
url: https://developer.apple.com/documentation/appintents/appintent/donate()-jp6k
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# donate()

*Instance Method*

Donates the app intent to the system.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@discardableResult func donate() -> IntentDonationIdentifier
```

## Return Value

An opaque identifier you can use to manage the donation later using an [`IntentDonationManager`](../intentdonationmanager.md) type.

## Discussion

When someone interacts with your app’s interface, create an app intent for the interaction and call this method. Donating intents helps the system predict future actions and improve the overall system experience. Don’t donate app intents that the system creates and asks you to handle.

Call this method to donate the intent synchronously, which you might do if you’re not using Swift concurrency. The system ignores any exceptions it encounters during the donation process.

## See Also

### Donating the intent to the system

- [`donate()`](donate()-1e60c.md) — Donates the app intent to the system asynchronously.
- [`donate(result:)`](donate(result_)-36cia~5bd482.md) — Donates the app intent and a result to the system asynchronously.
- [`donate(result:)`](donate(result_)-9b25i~61053d.md) — Donates the app intent and a result to the system asynchronously.
- [`callAsFunction(donate:)`](callasfunction(donate_)-3qvbt~5b635e.md) — Runs the intent’s action after resolving any parameters, returns the resulting value, and optionally donates the intent to the system.
- [`callAsFunction(donate:)`](callasfunction(donate_)-7v1om~10b24a.md) — Runs the intent’s action after resolving any parameters, and optionally donates the intent to the system.
