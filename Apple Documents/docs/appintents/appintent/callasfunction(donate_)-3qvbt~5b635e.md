---
title: "callAsFunction(donate:)"
path: /documentation/appintents/appintent/callasfunction(donate:)-3qvbt
url: https://developer.apple.com/documentation/appintents/appintent/callasfunction(donate:)-3qvbt
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# callAsFunction(donate:)

*Instance Method*

Runs the intent’s action after resolving any parameters, returns the resulting value, and optionally donates the intent to the system.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
func callAsFunction(donate donateOnCompletion: Bool = true) async throws -> Self.PerformResult.Value where Self.PerformResult : ReturnsValue
```

## Parameters

- `donateOnCompletion`: `true` if you want to donate the intent to the system after performing the action.

## Return Value

The value the action returns, if any.

## Discussion

Call this method when you want to perform the current app intent’s action. For example, you might call this method if you use your app intent types to implement your app’s underlying features. This method resolves the parameters of the intent, calls its [`perform()`](perform().md) method, and returns the resulting value.

## See Also

### Donating the intent to the system

- [`donate()`](donate()-1e60c.md) — Donates the app intent to the system asynchronously.
- [`donate()`](donate()-jp6k.md) — Donates the app intent to the system.
- [`donate(result:)`](donate(result_)-36cia~5bd482.md) — Donates the app intent and a result to the system asynchronously.
- [`donate(result:)`](donate(result_)-9b25i~61053d.md) — Donates the app intent and a result to the system asynchronously.
- [`callAsFunction(donate:)`](callasfunction(donate_)-7v1om~10b24a.md) — Runs the intent’s action after resolving any parameters, and optionally donates the intent to the system.
