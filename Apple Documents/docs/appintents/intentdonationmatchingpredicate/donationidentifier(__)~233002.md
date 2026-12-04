---
title: "donationIdentifier(_:)"
path: /documentation/appintents/intentdonationmatchingpredicate/donationidentifier(_:)
url: https://developer.apple.com/documentation/appintents/intentdonationmatchingpredicate/donationidentifier(_:)
kind: method
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# donationIdentifier(_:)

*Type Method*

Creates a predicate that matches a single, previous donation.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
static func donationIdentifier(_ identifier: IntentDonationIdentifier) -> IntentDonationMatchingPredicate
```

## Parameters

- `identifier`: A donation identifier you received after donating an app intent.

## Return Value

A predicate that matches the specified donation.

## Discussion

When you donate an app intent using the methods of [`IntentDonationManager`](../intentdonationmanager.md), the method returns a unique identifier for that donation. Use this method to create a predicate that matches only the donation you specified.

## See Also

### Creating a predicate

- [`entityIdentifier(_:)`](entityidentifier(__)~667e3a.md) — Creates a predicate to match any donation that contains the specified entity in a parameter.
- [`intentType(_:entityIdentifier:)`](intenttype(__entityidentifier_)~d805fd.md) — Creates a predicate to match app intents of the specified type that optionally refers to a specific entity.
