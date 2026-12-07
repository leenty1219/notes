---
title: "donationIdentifiers(_:)"
path: /documentation/appintents/intentdonationmatchingpredicate/donationidentifiers(_:)
url: https://developer.apple.com/documentation/appintents/intentdonationmatchingpredicate/donationidentifiers(_:)
kind: method
module: App Intents
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# donationIdentifiers(_:)

*Type Method*

Creates a predicate that matches one or more previous donations.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
static func donationIdentifiers(_ identifiers: [IntentDonationIdentifier]) -> IntentDonationMatchingPredicate
```

## Parameters

- `identifiers`: An array of donation identifiers you received after donating app intents.

## Return Value

A predicate that matches the specified donations.

## Discussion

When you donate an app intent using the methods of [`IntentDonationManager`](../intentdonationmanager.md), the method returns a unique identifier for that donation. Use this method to create a predicate that matches all of the donations you specified.
