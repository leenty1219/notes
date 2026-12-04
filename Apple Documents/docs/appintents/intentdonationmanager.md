---
title: "IntentDonationManager"
path: /documentation/appintents/intentdonationmanager
url: https://developer.apple.com/documentation/appintents/intentdonationmanager
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentDonationManager

*Structure*

A type you use to teach the system about the actions people take using your app.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentDonationManager
```

## Mentioned in

- [Donating your app’s data and actions to the system](donating-your-apps-data-and-actions-to-the-system.md)

## Overview

Use the shared `IntentDonationManager` instance to share your app’s actions with the system. When someone completes an interaction with your app, create a relevant app intent and donate it using this type. Over time, the system combines your donations with other information to identify patterns and predict the actions a person might take in the future. System features can then proactively suggest actions on the Lock Screen, in the Siri Suggestions widget, in Search, and in other system interfaces.

Make donations only for actions that people initiate from your app or its interface. For each donation, provide as much detail as you can about the action, and make the donation only after the person completes the action. If the action generates an interesting result, include a result value with your donation. You don’t need to donate app intents that the system creates on your behalf, because the system already donates them for you. For example, if someone uses the Shortcuts app to run one of your app intents, the system donates that app intent and any results automatically.

When a particular action is no longer relevant, delete it to improve the quality of future system suggestions. Make the removal of stale donations a routine cleanup task for your app. For example, you might remove donations when someone deletes the data associated with those donations, or if someone undoes an action shortly after performing it.

This type offers both synchronous and asynchronous methods to donate your app intents. Use the asynchronous methods when you need to know whether a donation succeeds or fails. For example, use the asynchronous methods to identify issues during testing or to ensure a donation actually succeeded in your production code. The asynchronous methods throw an error when a donation fails, while the synchronous methods fail quietly.

## Topics

### Getting the donation manager

- [`shared`](intentdonationmanager/shared.md) — The shared instance of this class.

### Donating intents to the system

- [`donate(intent:)`](intentdonationmanager/donate(intent_)-57fg4~791c10.md) — Donates the specified app intent to the system synchronously.
- [`donate(intent:)`](intentdonationmanager/donate(intent_)-hly2~1224d1.md) — Donates the specified app intent to the system asynchronously.
- [`donate(intent:result:)`](intentdonationmanager/donate(intent_result_)-1ltmi~bf1bc5.md) — Donates the specified app intent and result to the system asynchronously.
- [`donate(intent:result:)`](intentdonationmanager/donate(intent_result_)-7ztce~881d15.md) — Donates the specified app intent and result to the system synchronously.

### Deleting previous donations

- [`deleteDonations(matching:)`](intentdonationmanager/deletedonations(matching_)~671e45.md) — Deletes the donations that match the criteria in the specified predicate.

## See Also

### Donation management

- [`IntentDonationIdentifier`](intentdonationidentifier.md) — An opaque type that identifies a specific donation to the system.
- [`IntentDonationMatchingPredicate`](intentdonationmatchingpredicate.md) — A type you use to specify previously donated app intents.
