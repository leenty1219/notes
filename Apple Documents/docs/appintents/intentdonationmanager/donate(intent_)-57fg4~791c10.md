---
title: "donate(intent:)"
path: /documentation/appintents/intentdonationmanager/donate(intent:)-57fg4
url: https://developer.apple.com/documentation/appintents/intentdonationmanager/donate(intent:)-57fg4
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# donate(intent:)

*Instance Method*

Donates the specified app intent to the system synchronously.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@discardableResult func donate(intent: some AppIntent) -> IntentDonationIdentifier
```

## Parameters

- `intent`: An app intent for an action the person performed. Include enough information in the app intent for you to recreate the action later.

## Return Value

A unique identifier you can use to refer to the donation later. The method returns this value whether the donation succeeds or fails.

## Discussion

When someone completes an action in your app, call this method to donate a matching app intent. The system doesn’t run the app intent you provide, but uses the information to predict future actions. If an error occurs during the donation process, this method ignores the error.

## See Also

### Donating intents to the system

- [`donate(intent:)`](donate(intent_)-hly2~1224d1.md) — Donates the specified app intent to the system asynchronously.
- [`donate(intent:result:)`](donate(intent_result_)-1ltmi~bf1bc5.md) — Donates the specified app intent and result to the system asynchronously.
- [`donate(intent:result:)`](donate(intent_result_)-7ztce~881d15.md) — Donates the specified app intent and result to the system synchronously.
